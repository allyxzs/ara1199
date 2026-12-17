<p align="center"><img src="assets/demo.gif" alt="ARA 1199 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1199 logo" width="120"></p>

# ARA 1199 — Central Suprema Pessoas

**A família ARA 11xx inteira numa central de comando arco-íris — 99 agentes, 20 temas, 5 papéis + hub.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1199/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1199 é o catálogo e hub da família ARA 11xx (pessoas, cuidado & bem-estar): sono saudável, alimentação consciente, movimento diário, saúde mental, ansiedade, respiração, postura, visão, audição, saúde bucal, idosos, crianças, gestantes, cuidadores, acessibilidade física, neurodiversidade, luto, solidão, relações saudáveis e primeiros socorros. Cada tema tem Companheiro, Guia, Diário, Apoio e Plano (primeiros socorros fecha com 4 agentes, pois o ara1199 é este hub); cada cartão linka para `https://github.com/allyxzs/araNNNN` como texto puro — nada é buscado na rede.

- Busca por número ou nome em EN/PT/ES (sem acento também); filtro por tema e por papel (Companheiro/Guia/Diário/Apoio/Plano/Hub)
- Contadores grandes: 100 itens, 20 temas, 5 papéis + hub, mostrados agora
- Trilíngue EN (padrão) / PT / ES com preferência salva; CLI + API JSON local; demo offline determinística; gráfico SVG do próprio código

## Interface

![ARA 1199](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão do Rust, zero crates.

```bash
./bin/ara1199 demo
./bin/ara1199 catalog sono
./bin/ara1199 catalog --theme first-aid --role guide
./bin/ara1199 catalog exemplo/busca.json
./bin/ara1199 grafico assets/grafico.svg
./bin/ara1199 serve   # http://127.0.0.1:11990
make check
```

## Demo determinística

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

## Testes

```bash
cargo test
make check
```

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:11990`, sem rede externa, sem CDN, sem telemetria. Os links do GitHub são só texto/link; o catálogo nunca os busca.

## Limites honestos

Catálogo e hub local. Não presta atendimento médico, psicológico ou de emergência e não substitui profissionais de saúde nem serviços oficiais; em emergência ligue para o número de emergência local.

## Licença

MIT — veja [LICENSE](LICENSE).
