// Laufzeitmessung: startet einen aufzeichnenden Ollama-Proxy und das Backend,
// sendet die Fragen aus questions.json dreimal an /api/ask und speichert die Rohdaten.
// Aufruf im Projektstamm nach `cargo build`: node eval/measure.mjs <rohdaten.json>
import { spawn } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import http from "node:http";

const OLLAMA = "http://localhost:11434";
const MODEL = "qwen3-instruct:4b";
const PROXY_PORT = 11500;
const BACKEND = "127.0.0.1:8091";
const REPEATS = 3;

const out = process.argv[2];
if (!out) throw new Error("Zieldatei für die Rohdaten fehlt");
const { status, questions } = JSON.parse(readFileSync("eval/questions.json", "utf8"));
if (!status.startsWith("freigegeben")) throw new Error("Fragen sind nicht freigegeben");

let exchanges = [];
const proxy = http.createServer(async (req, res) => {
  const chunks = [];
  for await (const c of req) chunks.push(c);
  const body = Buffer.concat(chunks);
  try {
    const upstream = await fetch(OLLAMA + req.url, {
      method: req.method,
      headers: { "content-type": "application/json" },
      body: body.length ? body : undefined,
    });
    const text = await upstream.text();
    if (req.url === "/api/chat") {
      const request = JSON.parse(body);
      const response = JSON.parse(text);
      exchanges.push({
        model: request.model,
        messages: request.messages,
        inputTokens: response.prompt_eval_count ?? null,
        outputTokens: response.eval_count ?? null,
      });
    }
    res.writeHead(upstream.status, { "content-type": "application/json" }).end(text);
  } catch (e) {
    res.writeHead(502).end(String(e));
  }
});
await new Promise((ok) => proxy.listen(PROXY_PORT, "127.0.0.1", ok));

const backend = spawn("target/debug/rust-codeassistent.exe", {
  cwd: "backend",
  env: { ...process.env, OLLAMA_URL: `http://127.0.0.1:${PROXY_PORT}`, OLLAMA_MODEL: MODEL, BIND_ADDR: BACKEND },
  stdio: "inherit",
});

const ask = (question) =>
  fetch(`http://${BACKEND}/api/ask`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ question }),
  });

const contextLength = async () => {
  const ps = await (await fetch(`${OLLAMA}/api/ps`)).json();
  return ps.models.find((m) => m.name === MODEL)?.context_length ?? null;
};

try {
  // Modell vor der Messung laden, damit /api/ps einen Wert liefert.
  await fetch(`${OLLAMA}/api/generate`, { method: "POST", body: JSON.stringify({ model: MODEL }) });
  const contextBefore = await contextLength();
  await new Promise((ok) => setTimeout(ok, 1000));
  if (backend.exitCode !== null) throw new Error("Backend ist nicht gestartet");

  const results = [];
  const date = new Date().toISOString();
  for (let repeat = 1; repeat <= REPEATS; repeat++) {
    for (const q of questions) {
      exchanges = [];
      const start = performance.now();
      const response = await ask(q.question);
      const body = await response.text();
      const ms = Math.round(performance.now() - start);
      const answer = response.ok ? JSON.parse(body) : null;
      const x = exchanges.length === 1 ? exchanges[0] : null;
      results.push({
        id: q.id,
        repeat,
        status: response.status,
        ms,
        sources: answer?.sources.map((s) => s.file) ?? null,
        text: answer?.text ?? body,
        inputTokens: x?.inputTokens ?? null,
        outputTokens: x?.outputTokens ?? null,
        messages: x?.messages ?? null,
      });
      console.log(q.id, repeat, response.status, `${ms} ms`);
    }
  }
  const contextAfter = await contextLength();
  writeFileSync(out, JSON.stringify({ date, model: MODEL, contextBefore, contextAfter, results }, null, 2));
} finally {
  backend.kill();
  proxy.close();
}
