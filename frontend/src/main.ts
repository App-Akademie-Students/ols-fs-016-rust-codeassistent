import { ask, type Answer } from "./api";
import "./style.css";

function element<T extends HTMLElement>(id: string): T {
  const found = document.getElementById(id);
  if (!found) throw new Error(`Element #${id} fehlt`);
  return found as T;
}

const form = element<HTMLFormElement>("ask-form");
const input = element<HTMLTextAreaElement>("question");
const button = element<HTMLButtonElement>("submit");
const loading = element("loading");
const error = element("error");
const result = element("result");
const answerText = element("answer");
const sources = element<HTMLUListElement>("sources");
const noSources = element("no-sources");

/** Zeigt Antwort und Quellen an. Nur `textContent`, damit kein HTML ausgeführt wird. */
function showAnswer(answer: Answer): void {
  answerText.textContent = answer.text;
  sources.replaceChildren(
    ...answer.sources.map((source) => {
      const item = document.createElement("li");
      item.textContent = `${source.title} (Stand: ${source.updated})`;
      return item;
    }),
  );
  noSources.hidden = answer.sources.length > 0;
  result.hidden = false;
}

function setLoading(active: boolean): void {
  loading.hidden = !active;
  button.disabled = active;
}

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  const question = input.value.trim();
  error.hidden = true;
  result.hidden = true;
  if (!question) {
    error.textContent = "Bitte gib eine Frage ein.";
    error.hidden = false;
    return;
  }

  setLoading(true);
  try {
    showAnswer(await ask(question));
  } catch (e) {
    error.textContent = e instanceof Error ? e.message : String(e);
    error.hidden = false;
  } finally {
    setLoading(false);
  }
});
