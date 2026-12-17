<p align="center"><img src="assets/demo.gif" alt="ARA 1375 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1375 logo" width="120"></p>

# ARA 1375 — Curador de Folclore

**Selecciona y contextualiza acervos de folclore para una vitrina — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1375/actions/workflows/ci.yml/badge.svg)

## Qué hace

Puntúa cada acervo por completitud, fuentes documentadas y consentimiento de la comunidad, lo clasifica en vitrina / revisión / retención y muestra vacíos de cobertura antes de cualquier exposición.

- Vitrina de leyendas
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interfaz

![ARA 1375](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1375 demo
./bin/ara1375 curate exemplo/dados.json
./bin/ara1375 grafico assets/grafico.svg
./bin/ara1375 serve   # http://127.0.0.1:13750
make check
```

## Demo determinista

```text
ARA 1375 — Folklore Curator (demo, 2026-12-17)
- River Serpent Tales          score  95.2  showcase  Amazon Basin · river beings
- Headless Mule Accounts       score  80.8  showcase  Southeast · night riders
- Forest Guardian Songs        score  79.0  showcase  Atlantic Forest · forest guardians
- Drought Procession Chants    score  50.4  review    Northeast · rituals
- Pampas Ghost Lights          score  49.0  hold      South · apparitions
- Unlabelled Field Tapes       score  18.0  hold      Central-West · oral history
6 collections · 6 regions · mean score 62.1 · 2 on hold · top River Serpent Tales
```

## Entrada de ejemplo

See [`exemplo/dados.json`](exemplo/dados.json) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1375","porta":13750}` |
| GET | `/api/demo` | resumen determinista de la demo |
| POST | `/api/curate` | ejecutar con tu JSON `{"collections":[...]}` |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1:13750`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Organizador local de curaduría a partir de metadatos que aportas. No sustituye la consulta a las comunidades, a profesionales del patrimonio cultural ni a titulares de derechos; nunca exhibas material sensible sin consentimiento.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
