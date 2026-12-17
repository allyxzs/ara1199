//! Trilingual rainbow-neon command center page (EN default, PT, ES).
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1199 — People Supreme Central</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 480px at 8% -12%,#4c1d95,transparent),radial-gradient(820px 520px at 108% 112%,#831843,transparent),#0b0714;color:#faf5ff}
.wrap{max-width:1220px;margin:auto;padding:22px}
.arc{height:14px;border-radius:99px;background:linear-gradient(90deg,#f43f5e,#fb923c,#facc15,#a3e635,#34d399,#22d3ee,#38bdf8,#818cf8,#c084fc,#f472b6);box-shadow:0 0 28px rgba(192,132,252,.55)}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between;margin-top:18px}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ede9fe;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#f43f5e,#c084fc,#38bdf8);color:#fff}
h1{font-size:clamp(30px,5vw,54px);margin:20px 0 4px}.sub{color:#d8b4fe;max-width:760px;line-height:1.55}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:14px;margin-top:20px}
.kpi{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:20px;backdrop-filter:blur(14px)}
.kpi b{font-size:52px;display:block;line-height:1}.kpi span{color:#c4b5fd;font-weight:700}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.13);border-radius:28px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
input[type=search]{width:100%;border-radius:999px;border:1px solid rgba(255,255,255,.22);background:rgba(0,0,0,.35);color:#faf5ff;padding:15px 22px;font-size:17px}
.chips{display:flex;flex-wrap:wrap;gap:8px;margin-top:14px}
.chip{border:1px solid rgba(255,255,255,.2);background:rgba(255,255,255,.06);color:#ede9fe;border-radius:999px;padding:7px 14px;font-weight:700;cursor:pointer;font-size:13px}
.chip.on{color:#0b0714;background:linear-gradient(90deg,#facc15,#34d399,#38bdf8);border-color:transparent}
.themehead{display:flex;flex-wrap:wrap;gap:10px;align-items:center;margin:26px 0 12px}
.themehead h2{margin:0;font-size:24px}.dot{width:18px;height:18px;border-radius:50%;box-shadow:0 0 14px currentColor}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(215px,1fr));gap:12px}
.agent{border-radius:22px;padding:16px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-top:5px solid var(--c)}
.agent .num{font-size:30px;font-weight:800}.agent .name{font-weight:700;line-height:1.35;margin:6px 0}
.agent .meta{color:#c4b5fd;font-size:13px}.agent a{color:#7dd3fc;font-size:13px;word-break:break-all}
.note{color:#c4b5fd;font-size:14px;line-height:1.6;margin-top:18px}
</style></head><body><div class="wrap">
<div class="arc"></div>
<header><div class="pill"><strong style="padding:8px 12px">ARA 1199 · 11xx</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="kpis">
<div class="kpi"><b id="k-total">–</b><span data-i18n="k_total"></span></div>
<div class="kpi"><b id="k-themes">–</b><span data-i18n="k_themes"></span></div>
<div class="kpi"><b>5+1</b><span data-i18n="k_roles"></span></div>
<div class="kpi"><b id="k-shown">–</b><span data-i18n="k_shown"></span></div>
</section>
<section class="card">
<input type="search" id="q">
<div class="chips" id="themechips"></div>
<div class="chips" id="rolechips"></div>
<div id="catalog"></div>
<p class="note" id="empty" hidden data-i18n="empty"></p>
</section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"People Supreme Central",subtitle:"Rainbow command center of the ARA 11xx family — people, care & well-being: 99 agents (ara1100–ara1198) in 20 themes, plus this hub. Local search and filters; links are plain text, nothing is fetched.",k_total:"catalog entries",k_themes:"themes",k_roles:"roles + hub",k_shown:"shown now",search:"Search by number or name… e.g. 1150, sleep, cuidadores",all_themes:"All themes",all_roles:"All roles",empty:"No agent matches this search and filters.",agents:"agents",hub:"Hub",limits:"Honest limits: a local catalog and hub. It does not provide medical, psychological or emergency care and does not replace health professionals or official services; in an emergency call your local emergency number."},
pt:{title:"Central Suprema Pessoas",subtitle:"Central de comando arco-íris da família ARA 11xx — pessoas, cuidado & bem-estar: 99 agentes (ara1100–ara1198) em 20 temas, mais este hub. Busca e filtros locais; links são só texto, nada é buscado na rede.",k_total:"itens no catálogo",k_themes:"temas",k_roles:"papéis + hub",k_shown:"mostrados agora",search:"Busque por número ou nome… ex.: 1150, sono, cuidadores",all_themes:"Todos os temas",all_roles:"Todos os papéis",empty:"Nenhum agente combina com esta busca e filtros.",agents:"agentes",hub:"Hub",limits:"Limites honestos: catálogo e hub local. Não presta atendimento médico, psicológico ou de emergência e não substitui profissionais de saúde nem serviços oficiais; em emergência ligue para o número de emergência local."},
es:{title:"Central Suprema de Personas",subtitle:"Central de mando arcoíris de la familia ARA 11xx — personas, cuidado y bienestar: 99 agentes (ara1100–ara1198) en 20 temas, más este hub. Búsqueda y filtros locales; los enlaces son solo texto, no se descarga nada.",k_total:"elementos del catálogo",k_themes:"temas",k_roles:"roles + hub",k_shown:"mostrados ahora",search:"Busca por número o nombre… ej.: 1150, sueño, cuidadores",all_themes:"Todos los temas",all_roles:"Todos los roles",empty:"Ningún agente coincide con esta búsqueda y filtros.",agents:"agentes",hub:"Hub",limits:"Límites honestos: catálogo y hub local. No brinda atención médica, psicológica ni de emergencia y no sustituye a profesionales de la salud ni servicios oficiales; en una emergencia llama a tu número local de emergencias."}};
const COLORS=["#f43f5e","#fb923c","#facc15","#a3e635","#34d399","#22d3ee","#38bdf8","#818cf8","#c084fc","#f472b6"];
let lang=localStorage.getItem("ara1199-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,theme="",role="";
const fold=s=>s.toLowerCase().normalize("NFD").replace(/[\u0300-\u036f]/g,"");
function themeName(k){if(k==="hub")return I18N[lang].hub;const t=data.themes.find(t=>t.key===k);return t?t[lang]:k;}
function roleName(k){const r=data.roles.find(r=>r.key===k);return r?r[lang]:k;}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 document.getElementById("q").placeholder=I18N[lang].search;
 if(data){chips();render();}}
function chips(){const t=I18N[lang];
 document.getElementById("themechips").innerHTML='<button class="chip'+(theme===""?" on":"")+'" data-theme="">'+t.all_themes+'</button>'+
  data.themes.map((x,i)=>'<button class="chip'+(theme===x.key?" on":"")+'" data-theme="'+x.key+'" style="border-color:'+COLORS[i%10]+'">'+x[lang]+'</button>').join("");
 document.getElementById("rolechips").innerHTML='<button class="chip'+(role===""?" on":"")+'" data-role="">'+t.all_roles+'</button>'+
  data.roles.map(x=>'<button class="chip'+(role===x.key?" on":"")+'" data-role="'+x.key+'">'+x[lang]+' · '+x.count+'</button>').join("");
 document.querySelectorAll("[data-theme]").forEach(b=>b.onclick=()=>{theme=b.dataset.theme;chips();render();});
 document.querySelectorAll("[data-role]").forEach(b=>b.onclick=()=>{role=b.dataset.role;chips();render();});}
function render(){const q=fold(document.getElementById("q").value.trim());
 const found=data.catalog.filter(e=>(!theme||e.theme===theme)&&(!role||e.role===role)&&
  (!q||String(e.number).includes(q)||fold(e.name_pt).includes(q)||fold(e.name_en).includes(q)||fold(e.name_es).includes(q)));
 document.getElementById("k-shown").textContent=found.length;
 document.getElementById("empty").hidden=found.length>0;
 const groups=[...data.themes.map(t=>t.key),"hub"];
 document.getElementById("catalog").innerHTML=groups.map((g,gi)=>{
  const items=found.filter(e=>e.theme===g); if(!items.length)return "";
  const c=COLORS[gi%10];
  return '<div class="themehead"><span class="dot" style="background:'+c+';color:'+c+'"></span><h2>'+themeName(g)+'</h2><span>'+items.length+' '+I18N[lang].agents+'</span></div>'+
   '<div class="grid">'+items.map(e=>'<article class="agent" style="--c:'+c+'"><div class="num">ara'+e.number+'</div><div class="name">'+e["name_"+lang]+'</div><div class="meta">'+themeName(e.theme)+' · '+roleName(e.role)+'</div><a href="'+e.url+'">github.com/allyxzs/ara'+e.number+'</a></article>').join("")+'</div>';
 }).join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1199-lang",lang);apply();});
document.getElementById("q").addEventListener("input",render);
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;
 document.getElementById("k-total").textContent=d.total;
 document.getElementById("k-themes").textContent=d.themes_count;apply();});
apply();
</script></body></html>
"##;
