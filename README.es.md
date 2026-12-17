<p align="center"><img src="assets/demo.gif" alt="ARA 1199 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1199 logo" width="120"></p>

# ARA 1199 — Central Suprema de Personas

**Toda la familia ARA 11xx en una central de mando arcoíris — 99 agentes, 20 temas, 5 roles + hub.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1199/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1199 es el catálogo y hub de la familia ARA 11xx (personas, cuidado y bienestar): sueño saludable, alimentación consciente, movimiento diario, salud mental, ansiedad, respiración, postura, visión, audición, salud bucal, personas mayores, niños, embarazo, cuidadores, accesibilidad física, neurodiversidad, duelo, soledad, relaciones saludables y primeros auxilios. Cada tema tiene Compañero, Guía, Diario, Apoyo y Plan (primeros auxilios cierra con 4 agentes, porque ara1199 es este hub); cada tarjeta enlaza a `https://github.com/allyxzs/araNNNN` como texto simple — no se descarga nada.

- Búsqueda por número o nombre en EN/PT/ES (también sin acentos); filtro por tema y por rol (Compañero/Guía/Diario/Apoyo/Plan/Hub)
- Contadores grandes: 100 elementos, 20 temas, 5 roles + hub, mostrados ahora
- Trilingüe EN (predeterminado) / PT / ES con preferencia guardada; CLI + API JSON local; demo determinista sin conexión; gráfico SVG del propio código

## Interfaz

![ARA 1199](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar de Rust, cero crates.

```bash
./bin/ara1199 demo
./bin/ara1199 catalog sono
./bin/ara1199 catalog --theme first-aid --role guide
./bin/ara1199 catalog exemplo/busca.json
./bin/ara1199 grafico assets/grafico.svg
./bin/ara1199 serve   # http://127.0.0.1:11990
make check
```

## Demo determinista

```text
ARA 1199 — People Supreme Central (demo, 2026-12-17)
100 entries · 99 agents (ara1100-ara1198) · 20 themes · 6 roles (incl. hub)
- sleep                      ara1100-ara1104  Healthy Sleep
- mindful-eating             ara1105-ara1109  Mindful Eating
- daily-movement             ara1110-ara1114  Daily Movement
- mental-health              ara1115-ara1119  Mental Health
- anxiety                    ara1120-ara1124  Anxiety
- breathing                  ara1125-ara1129  Breathing
- posture                    ara1130-ara1134  Posture
- vision                     ara1135-ara1139  Vision
- hearing                    ara1140-ara1144  Hearing
- oral-health                ara1145-ara1149  Oral Health
- older-adults               ara1150-ara1154  Older Adults
- children                   ara1155-ara1159  Children
- pregnancy                  ara1160-ara1164  Pregnancy
- caregivers                 ara1165-ara1169  Caregivers
- physical-accessibility     ara1170-ara1174  Physical Accessibility
- neurodiversity             ara1175-ara1179  Neurodiversity
- grief                      ara1180-ara1184  Grief
- loneliness                 ara1185-ara1189  Loneliness
- healthy-relationships      ara1190-ara1194  Healthy Relationships
- first-aid                  ara1195-ara1198  First Aid
- ara1100 Healthy Sleep Companion                https://github.com/allyxzs/ara1100
- ara1150 Older Adults Companion                 https://github.com/allyxzs/ara1150
- ara1198 First Aid Support                      https://github.com/allyxzs/ara1198
- ara1199 People Supreme Central                 https://github.com/allyxzs/ara1199
```

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1199","porta":11990}`
- `GET /api/demo` — full catalog with themes, roles and counts
- `GET /api/catalog?q=sono&theme=sleep&role=guide`
- `POST /api/search` — `{"q":"luto","theme":"","role":"diary"}`

## Pruebas

```bash
cargo test
make check
```

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1:11990`, sin red externa, sin CDN, sin telemetría. Los enlaces de GitHub son solo texto/enlace; el catálogo nunca los descarga.

## Límites honestos

Catálogo y hub local. No brinda atención médica, psicológica ni de emergencia y no sustituye a profesionales de la salud ni servicios oficiales; en una emergencia llama a tu número local de emergencias.

## Licencia

MIT — ver [LICENSE](LICENSE).
