# Info

## Sessiondaten
zeigt dir die zuletzt aktive Claude-Sitzung mit Projektpfad, Modell und Tokenzahlen:

### Tabelle: Token Input/Output
npx ccusage@latest claude session --breakdown


## Lezte Session: Token Input/Output
(npx ccusage@latest claude session --json | ConvertFrom-Json).sessions | Sort-Object lastActivity -Descending | Select-Object -First 1 | Format-List projectPath, lastActivity, sessionId, modelsUsed, inputTokens, outputTokens, cacheCreationTokens, cacheReadTokens

