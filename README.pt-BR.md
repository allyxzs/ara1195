<p align="center"><img src="assets/demo.gif" alt="ARA 1195 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1195 logo" width="120"></p>

# ARA 1195 — Companheiro de Primeiros Socorros

**prontidão do kit de primeiros socorros: quantidades, mínimos e validades.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1195/actions/workflows/ci.yml/badge.svg)

> ⚠️ RESSALVA FORTE: Esta ferramenta NÃO substitui serviço de emergência nem atendimento médico. Em emergência, ligue imediatamente para o serviço de emergência local e siga orientação profissional.

## O que faz

ARA 1195: prontidão do kit de primeiros socorros: quantidades, mínimos e validades. Só biblioteca padrão, zero dependências. Interface trilíngue EN (padrão) / PT / ES com seletor e preferência salva.

## Interface

![ARA 1195](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

```bash
./bin/ara1195 demo
./bin/ara1195 check exemplo/kit.json
./bin/ara1195 grafico assets/grafico.svg
./bin/ara1195 serve   # http://127.0.0.1:11950
make check
```

## Demo determinística

Fictional fixed data, reference date 2026-12-17, fully offline. Run `./bin/ara1195 demo`.

## Entrada de exemplo

See [`exemplo/kit.json`](exemplo/kit.json).

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1195","porta":11950}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/check` | main analysis (JSON body like the example) |

## Testes

```bash
make test
make check
```

## Privacidade

127.0.0.1:11950 only, offline, no telemetry, no CDN, no cloud. Language preference in `localStorage`.

## Limites honestos

RESSALVA FORTE: Esta ferramenta NÃO substitui serviço de emergência nem atendimento médico. Em emergência, ligue imediatamente para o serviço de emergência local e siga orientação profissional. Guidance here is general organization/education only, may be incomplete or outdated, and must be checked against current official first-aid training. Never delay calling emergency services to use this tool.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
