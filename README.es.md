<p align="center"><img src="assets/demo.gif" alt="ARA 1195 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1195 logo" width="120"></p>

# ARA 1195 — Compañero de Primeros Auxilios

**preparación del botiquín: cantidades, mínimos y vencimientos.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1195/actions/workflows/ci.yml/badge.svg)

> ⚠️ ADVERTENCIA FUERTE: Esta herramienta NO sustituye a los servicios de emergencia ni la atención médica. En una emergencia, llame de inmediato al servicio de emergencia local y siga la orientación profesional.

## Qué hace

ARA 1195: preparación del botiquín: cantidades, mínimos y vencimientos. Solo biblioteca estándar, cero dependencias. Interfaz trilingüe EN (predeterminado) / PT / ES con selector y preferencia guardada.

## Interfaz

![ARA 1195](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

```bash
./bin/ara1195 demo
./bin/ara1195 check exemplo/kit.json
./bin/ara1195 grafico assets/grafico.svg
./bin/ara1195 serve   # http://127.0.0.1:11950
make check
```

## Demo determinista

Fictional fixed data, reference date 2026-12-17, fully offline. Run `./bin/ara1195 demo`.

## Entrada de ejemplo

See [`exemplo/kit.json`](exemplo/kit.json).

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1195","porta":11950}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/check` | main analysis (JSON body like the example) |

## Pruebas

```bash
make test
make check
```

## Privacidad

127.0.0.1:11950 only, offline, no telemetry, no CDN, no cloud. Language preference in `localStorage`.

## Límites honestos

ADVERTENCIA FUERTE: Esta herramienta NO sustituye a los servicios de emergencia ni la atención médica. En una emergencia, llame de inmediato al servicio de emergencia local y siga la orientación profesional. Guidance here is general organization/education only, may be incomplete or outdated, and must be checked against current official first-aid training. Never delay calling emergency services to use this tool.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
