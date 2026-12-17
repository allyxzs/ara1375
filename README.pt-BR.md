<p align="center"><img src="assets/demo.gif" alt="ARA 1375 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1375 logo" width="120"></p>

# ARA 1375 — Curador de Folclore

**Selecione e contextualize acervos de folclore para uma vitrine — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1375/actions/workflows/ci.yml/badge.svg)

## O que faz

Pontua cada acervo por completude, fontes documentadas e consentimento da comunidade, classifica em vitrine / revisão / retenção e mostra lacunas de cobertura antes de qualquer exposição.

- Vitrine de lendas
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interface

![ARA 1375](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1375 demo
./bin/ara1375 curate exemplo/dados.json
./bin/ara1375 grafico assets/grafico.svg
./bin/ara1375 serve   # http://127.0.0.1:13750
make check
```

## Demo determinística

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

## Entrada de exemplo

See [`exemplo/dados.json`](exemplo/dados.json) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1375","porta":13750}` |
| GET | `/api/demo` | resumo determinístico da demo |
| POST | `/api/curate` | rodar no seu JSON `{"collections":[...]}` |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1:13750`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Organizador local de curadoria a partir de metadados que você fornece. Não substitui consulta às comunidades, profissionais de patrimônio cultural nem detentores de direitos; nunca exponha material sensível sem consentimento.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
