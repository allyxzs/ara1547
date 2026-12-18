//! Trilingual banner-wall page for ARA 1547 (EN default, PT, ES).
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1547 — Union Rights Notebook</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 10% -10%,#7f1d1d,transparent),radial-gradient(800px 520px at 110% 110%,#450a0a,transparent),#120303;color:#fef2f2}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#fecaca;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#ef4444,#f97316);color:#fff}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px;letter-spacing:-.5px}.sub{color:#fca5a5;max-width:760px;line-height:1.55}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:14px;margin-top:18px}
.stat{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:24px;padding:18px;backdrop-filter:blur(14px)}
.stat small{color:#fca5a5;font-weight:800;text-transform:uppercase;letter-spacing:.08em}.stat b{display:block;font-size:46px;margin-top:4px}
.stat.hot{border-color:#ef4444;box-shadow:0 0 24px rgba(239,68,68,.35)}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.13);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.wall{display:grid;grid-template-columns:repeat(auto-fit,minmax(250px,1fr));gap:20px;margin-top:8px}
.banner{position:relative;border-radius:6px 6px 18px 18px;padding:26px 18px 18px;background:linear-gradient(180deg,rgba(255,255,255,.13),rgba(255,255,255,.05));border:1px solid rgba(255,255,255,.18);border-top:14px solid #ef4444}
.banner:nth-child(odd){transform:rotate(-.7deg)}.banner:nth-child(even){transform:rotate(.7deg)}
.banner:before,.banner:after{content:"";position:absolute;top:-14px;width:10px;height:10px;border-radius:50%;background:#fef2f2;box-shadow:0 0 10px #ef4444}
.banner:before{left:22px}.banner:after{right:22px}
.banner.expired{border-top-color:#7f1d1d;opacity:.82}.banner.renew_now{border-top-color:#ef4444}
.banner.watch{border-top-color:#f59e0b}.banner.active{border-top-color:#22c55e}
.banner .theme{display:inline-block;border-radius:999px;padding:4px 12px;background:rgba(239,68,68,.22);color:#fecaca;font-size:12px;font-weight:800;text-transform:uppercase;letter-spacing:.07em}
.banner h3{margin:12px 0 2px;font-size:21px;line-height:1.25}
.banner .big{font-size:52px;font-weight:900;line-height:1;margin:12px 0 2px}
.banner .big small{font-size:16px;color:#fca5a5;font-weight:700}
.banner p{color:#fecaca;font-size:14px;line-height:1.5;margin:6px 0}
.badge{display:inline-block;border-radius:999px;padding:5px 13px;font-weight:800;font-size:13px;background:#ef4444;color:#fff}
.badge.expired{background:#7f1d1d}.badge.watch{background:#f59e0b;color:#451a03}.badge.active{background:#22c55e;color:#052e16}
input[type=search]{width:100%;max-width:420px;border-radius:999px;border:1px solid rgba(255,255,255,.25);background:#1c0505;color:#fef2f2;padding:12px 18px;font-size:15px}
.tools{display:flex;flex-wrap:wrap;gap:12px;align-items:center;justify-content:space-between;margin-bottom:6px}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#1c0505;color:#fef2f2;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#ef4444,#f97316);color:#fff;cursor:pointer;margin-top:12px}
.note{color:#fca5a5;font-size:14px;line-height:1.6;margin-top:16px}
.legal{border:1px solid #ef4444;border-radius:18px;padding:16px 18px;background:rgba(239,68,68,.12)}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1547</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="stats" id="stats"></section>
<section class="card"><div class="tools"><h2 data-i18n="wall" style="margin:0"></h2>
<input type="search" id="q"></div><div class="wall" id="wall"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note legal" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Union Rights Notebook",subtitle:"A banner wall for your collective agreement: every clause pinned up with its validity window, days left before expiry or renewal, deadline alerts and search by theme — private and offline.",wall:"The banner wall",search:"Search title, theme or source…",alerts:"Deadline alerts",expired:"Expired",renew_now:"Renew now",watch:"Watch",active:"Active",days:"days left",valid:"Valid",to:"to",try:"Pin your own clauses",tryhint:"Paste JSON like the example (reference_date + clauses with title, theme, starts, ends, source) and build your wall locally.",analyze:"Build the wall",ok:"Wall updated.",err:"Invalid JSON or dates.",limits:"Honest legal limits: this notebook is a personal organizer for dates and clauses you enter. It does not replace a lawyer, your union or any official body, and it is not legal advice. Always check the collective agreement currently in force and current legislation before acting.",wages:"wages",benefits:"benefits",hours:"hours",health:"health",stability:"stability",union:"union"},
pt:{title:"Caderno de Direitos Sindicais",subtitle:"Uma parede de faixas para o seu acordo coletivo: cada cláusula pendurada com sua vigência, dias restantes até o vencimento ou renovação, alertas de prazos e busca por tema — privado e offline.",wall:"A parede de faixas",search:"Buscar título, tema ou fonte…",alerts:"Alertas de prazo",expired:"Vencida",renew_now:"Renovar já",watch:"Observar",active:"Vigente",days:"dias restantes",valid:"Vigência",to:"a",try:"Pendure suas cláusulas",tryhint:"Cole JSON como o exemplo (reference_date + clauses com title, theme, starts, ends, source) e monte sua parede localmente.",analyze:"Montar a parede",ok:"Parede atualizada.",err:"JSON ou datas inválidas.",limits:"Limites jurídicos honestos: este caderno é um organizador pessoal de datas e cláusulas que você registra. Não substitui advogado, o seu sindicato nem qualquer órgão oficial, e não é orientação jurídica. Confira sempre o acordo coletivo vigente e a legislação atual antes de agir.",wages:"salários",benefits:"benefícios",hours:"jornada",health:"saúde",stability:"estabilidade",union:"sindicato"},
es:{title:"Cuaderno de Derechos Sindicales",subtitle:"Un muro de pancartas para tu convenio colectivo: cada cláusula colgada con su vigencia, días restantes hasta el vencimiento o la renovación, alertas de plazos y búsqueda por tema — privado y sin conexión.",wall:"El muro de pancartas",search:"Buscar título, tema o fuente…",alerts:"Alertas de plazo",expired:"Vencida",renew_now:"Renovar ya",watch:"Vigilar",active:"Vigente",days:"días restantes",valid:"Vigencia",to:"a",try:"Cuelga tus cláusulas",tryhint:"Pega JSON como el ejemplo (reference_date + clauses con title, theme, starts, ends, source) y arma tu muro localmente.",analyze:"Armar el muro",ok:"Muro actualizado.",err:"JSON o fechas no válidas.",limits:"Límites jurídicos honestos: este cuaderno es un organizador personal de fechas y cláusulas que registras. No sustituye a un abogado, a tu sindicato ni a ningún organismo oficial, y no es asesoramiento jurídico. Consulta siempre el convenio colectivo vigente y la legislación actual antes de actuar.",wages:"salarios",benefits:"beneficios",hours:"jornada",health:"salud",stability:"estabilidad",union:"sindicato"}};
let lang=localStorage.getItem("ara1547-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 document.getElementById("q").placeholder=I18N[lang].search;
 if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById("stats").innerHTML=
  '<div class="stat hot"><small>'+t.alerts+'</small><b>'+data.alerts+'</b></div>'+
  '<div class="stat"><small>'+t.expired+'</small><b>'+data.expired+'</b></div>'+
  '<div class="stat"><small>'+t.renew_now+'</small><b>'+data.renew_now+'</b></div>'+
  '<div class="stat"><small>'+t.watch+'</small><b>'+data.watch+'</b></div>'+
  '<div class="stat"><small>'+t.active+'</small><b>'+data.active+'</b></div>';
 const q=document.getElementById("q").value.trim().toLowerCase();
 const rows=data.entries.filter(e=>!q||e.title.toLowerCase().includes(q)||e.theme.toLowerCase().includes(q)||(t[e.theme]||"").includes(q)||e.source.toLowerCase().includes(q));
 document.getElementById("wall").innerHTML=rows.map(e=>
  '<article class="banner '+e.status+'"><span class="theme">'+(t[e.theme]||e.theme)+'</span><h3>'+e.title+'</h3>'+
  '<div class="big">'+e.days_left+' <small>'+t.days+'</small></div>'+
  '<p>'+t.valid+': '+e.starts+' '+t.to+' '+e.ends+'</p><p>'+e.source+'</p>'+
  '<span class="badge '+e.status+'">'+t[e.status]+'</span></article>').join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1547-lang",lang);apply();});
document.getElementById("q").oninput=()=>{if(data)render();};
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/notebook",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({reference_date:"2026-12-18",clauses:[{title:"Meal allowance",theme:"benefits",starts:"2026-01-01",ends:"2026-12-31",source:"Collective agreement, clause 12"}]},null,2);
apply();
</script></body></html>
"#;
