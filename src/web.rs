//! Trilingual page (EN default, PT, ES).
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1375 — Folklore Curator</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 14% -10%,#14532d,transparent),radial-gradient(800px 500px at 112% 112%,#14532d,transparent),#04120a;color:#ecfdf5}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ecfdf5;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#4ade80,#a3e635);color:#111}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#9fd8b4;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);margin-top:18px}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:14px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px;min-width:0}
.kpi b{font-size:clamp(24px,4vw,38px);display:block;overflow-wrap:anywhere}.kpi span{color:#9fd8b4;font-size:13px;text-transform:uppercase;letter-spacing:.06em}
.item strong{font-size:19px;display:block;overflow-wrap:anywhere}.item .meta{color:#9fd8b4;display:block;margin:6px 0;overflow-wrap:anywhere}
.bar{height:11px;border-radius:99px;background:rgba(255,255,255,.15);margin-top:10px;overflow:hidden}.bar i{display:block;height:100%;background:linear-gradient(90deg,#4ade80,#a3e635)}
.chip{display:inline-block;border:1px solid #4ade80;color:#4ade80;border-radius:999px;padding:3px 12px;font-weight:700;font-size:13px}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:rgba(0,0,0,.35);color:#ecfdf5;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#4ade80,#a3e635);color:#111;cursor:pointer;margin-top:12px}
.note{color:#9fd8b4;font-size:14px;line-height:1.55;margin-top:16px}
.items{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:16px}.item{border-radius:18px 18px 8px 8px;padding:20px 18px 26px;background:linear-gradient(180deg,rgba(255,255,255,.13),rgba(255,255,255,.04));border:1px solid rgba(255,255,255,.22);border-bottom:10px solid #4ade80;box-shadow:inset 0 0 40px rgba(255,255,255,.05)}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1375</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><div class="kpis">
<div class="kpi"><span data-i18n="k1"></span><b id="k-count">–</b></div>
<div class="kpi"><span data-i18n="k2"></span><b id="k-mean">–</b></div>
<div class="kpi"><span data-i18n="k3"></span><b id="k-top">–</b></div>
<div class="kpi"><span data-i18n="k4"></span><b id="k-flag">–</b></div></div></section>
<section class="card"><h2 data-i18n="hero"></h2><div class="items" id="items"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="run"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en":{"title":"Folklore Curator","subtitle":"Select and contextualize folklore collections for a showcase — on your machine only.","hero":"Legend showcase","k1":"Collections","k2":"Mean curation score","k3":"Top collection","k4":"On hold","list":"Ranking","try":"Try your own data","tryhint":"Paste JSON like the example ({\"collections\":[...]}) and run it locally.","run":"Run","limits":"A local curation organizer based on metadata you provide. It does not replace community consultation, cultural-heritage professionals or rights holders; never exhibit sensitive material without consent.","ok":"Updated.","err":"Invalid JSON or data.","score":"score","showcase":"showcase","review":"review","hold":"hold"},"pt":{"title":"Curador de Folclore","subtitle":"Selecione e contextualize acervos de folclore para uma vitrine — só na sua máquina.","hero":"Vitrine de lendas","k1":"Acervos","k2":"Pontuação média de curadoria","k3":"Acervo em destaque","k4":"Retidos","list":"Classificação","try":"Teste seus próprios dados","tryhint":"Cole JSON como o exemplo ({\"collections\":[...]}) e rode localmente.","run":"Executar","limits":"Organizador local de curadoria a partir de metadados que você fornece. Não substitui consulta às comunidades, profissionais de patrimônio cultural nem detentores de direitos; nunca exponha material sensível sem consentimento.","ok":"Atualizado.","err":"JSON ou dados inválidos.","score":"pontos","showcase":"vitrine","review":"revisão","hold":"retido"},"es":{"title":"Curador de Folclore","subtitle":"Selecciona y contextualiza acervos de folclore para una vitrina — solo en tu máquina.","hero":"Vitrina de leyendas","k1":"Acervos","k2":"Puntuación media de curaduría","k3":"Acervo destacado","k4":"Retenidos","list":"Clasificación","try":"Prueba tus propios datos","tryhint":"Pega JSON como el ejemplo ({\"collections\":[...]}) y ejecútalo localmente.","run":"Ejecutar","limits":"Organizador local de curaduría a partir de metadatos que aportas. No sustituye la consulta a las comunidades, a profesionales del patrimonio cultural ni a titulares de derechos; nunca exhibas material sensible sin consentimiento.","ok":"Actualizado.","err":"JSON o datos no válidos.","score":"puntos","showcase":"vitrina","review":"revisión","hold":"retenido"}};
let lang=localStorage.getItem("ara1375-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang],d=data;
 document.getElementById("k-count").textContent=d.count;
 document.getElementById("k-mean").textContent=Number(d.mean_score).toFixed(1);
 document.getElementById("k-top").textContent=d.top;
 document.getElementById("k-flag").textContent=d.flagged;
 document.getElementById("items").innerHTML=d.items.map(i=>'<div class="item"><strong>'+i.name+'</strong><span class="meta">'+i.meta+'</span><span class="chip">'+(t[i.status]||i.status)+'</span><div class="bar"><i style="width:'+Math.min(100,Math.max(0,i.score))+'%"></i></div><span class="meta">'+t.score+' '+Number(i.score).toFixed(1)+'</span></div>').join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1375-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/curate",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value="{\"collections\": [{\"title\": \"River Serpent Tales\", \"region\": \"Amazon Basin\", \"theme\": \"river beings\", \"completeness\": 92, \"sources\": 5, \"consent\": true}, {\"title\": \"Headless Mule Accounts\", \"region\": \"Southeast\", \"theme\": \"night riders\", \"completeness\": 78, \"sources\": 4, \"consent\": true}, {\"title\": \"Forest Guardian Songs\", \"region\": \"Atlantic Forest\", \"theme\": \"forest guardians\", \"completeness\": 85, \"sources\": 3, \"consent\": true}, {\"title\": \"Drought Procession Chants\", \"region\": \"Northeast\", \"theme\": \"rituals\", \"completeness\": 64, \"sources\": 2, \"consent\": false}, {\"title\": \"Pampas Ghost Lights\", \"region\": \"South\", \"theme\": \"apparitions\", \"completeness\": 55, \"sources\": 1, \"consent\": true}, {\"title\": \"Unlabelled Field Tapes\", \"region\": \"Central-West\", \"theme\": \"oral history\", \"completeness\": 30, \"sources\": 0, \"consent\": false}]}";
apply();
</script></body></html>
"#;
