// Aufruf von `POST /api/ask` und Typen der Antwort.

export interface Source {
  file: string;
  title: string;
  source: string;
  updated: string;
}

export interface Answer {
  text: string;
  sources: Source[];
}

/** Sendet die Frage an das Backend. Wirft einen `Error` mit anzeigbarer Meldung. */
export async function ask(question: string): Promise<Answer> {
  let response: Response;
  try {
    response = await fetch("/api/ask", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ question }),
    });
  } catch {
    throw new Error("Der Server ist nicht erreichbar.");
  }

  // Der Vite-Proxy antwortet ohne JSON, wenn das Backend nicht läuft.
  const body = await response.json().catch(() => null);
  if (!response.ok) {
    throw new Error(body?.error ?? `Die Anfrage ist fehlgeschlagen (HTTP ${response.status}).`);
  }
  if (body === null) {
    throw new Error("Der Server hat keine gültige Antwort geliefert.");
  }
  return body as Answer;
}
