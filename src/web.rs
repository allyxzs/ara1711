//! Trilingual page for ARA 1711 (EN default, PT, ES) — three-sport ring hero.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1711 — Triathlon Race Planner</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 10% -10%,#0c4a6e,transparent),radial-gradient(820px 520px at 112% 112%,#164e2e,transparent),#030d17;color:#e0f2fe}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#bae6fd;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#38bdf8,#22d3ee);color:#082f49}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#a5d8f5;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.hero{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:22px;align-items:center}
.ringbox{text-align:center}.ringbox svg{max-width:330px;width:100%;height:auto}
.legend{display:flex;flex-wrap:wrap;gap:10px;justify-content:center;margin-top:8px}
.legend span{border-radius:999px;padding:6px 14px;background:rgba(255,255,255,.08);font-weight:700;font-size:14px}
.swim{color:#38bdf8}.bike{color:#a3e635}.run{color:#fb7185}.trans{color:#cbd5e1}
.big{font-size:clamp(44px,7vw,72px);font-weight:800;line-height:1}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:14px;margin-top:14px}
.stat{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12)}
.stat b{font-size:34px;display:block;margin-top:6px}.stat small{color:#a5d8f5}
.bar{height:12px;border-radius:99px;background:rgba(255,255,255,.15);margin-top:10px;overflow:hidden}
.bar i{display:block;height:100%}
.timeline{display:flex;flex-wrap:wrap;gap:10px;margin-top:12px}
.cp{flex:1 1 150px;border-radius:18px;padding:14px;background:rgba(56,189,248,.12);border:1px solid rgba(56,189,248,.4)}
.cp b{font-size:24px;display:block}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;cursor:pointer;border:1px solid transparent}
.row.sel{border-color:#38bdf8}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#04121f;color:#e0f2fe;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#38bdf8,#22d3ee);color:#082f49;cursor:pointer;margin-top:12px}
.note{color:#93c5e8;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1711</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card hero">
<div class="ringbox"><svg viewBox="0 0 300 300" role="img" aria-label="three-sport ring">
<circle cx="150" cy="150" r="118" fill="none" stroke="rgba(255,255,255,.1)" stroke-width="34"/>
<circle id="arc-swim" cx="150" cy="150" r="118" fill="none" stroke="#38bdf8" stroke-width="34" stroke-linecap="round" transform="rotate(-90 150 150)"/>
<circle id="arc-bike" cx="150" cy="150" r="118" fill="none" stroke="#a3e635" stroke-width="34" stroke-linecap="round" transform="rotate(-90 150 150)"/>
<circle id="arc-run" cx="150" cy="150" r="118" fill="none" stroke="#fb7185" stroke-width="34" stroke-linecap="round" transform="rotate(-90 150 150)"/>
<text id="ringtotal" x="150" y="146" text-anchor="middle" font-size="40" font-weight="800" fill="#ffffff">–</text>
<text id="ringcat" x="150" y="178" text-anchor="middle" font-size="17" fill="#bae6fd">–</text></svg>
<div class="legend"><span class="swim" data-i18n="swim"></span><span class="bike" data-i18n="bike"></span><span class="run" data-i18n="run"></span></div></div>
<div><h2 id="racename">–</h2><div class="big" id="total">–</div>
<p class="note" id="goalnote"></p>
<div class="grid" id="splits"></div></div>
</section>
<section class="card"><h2 data-i18n="checkpoints"></h2><div class="timeline" id="cps"></div>
<h3 data-i18n="advice"></h3><ul id="advice"></ul></section>
<section class="card"><h2 data-i18n="nutrition"></h2><div class="grid" id="nutri"></div></section>
<section class="card"><h2 data-i18n="races"></h2><div id="rows"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="plan"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Triathlon Race Planner",subtitle:"One ring, three sports: swim, bike and run splits with transitions, cumulative checkpoints and a fueling plan — private and offline.",swim:"Swim",bike:"Bike",run:"Run",transitions:"Transitions",checkpoints:"Cumulative checkpoints",advice:"Race-day advice",nutrition:"Nutrition plan (bike + run)",races:"Planned races",try:"Plan your race",tryhint:"Paste JSON like the example ({\"races\":[...]}) with distances, paces, temperature and goal, and plan locally.",plan:"Plan",limits:"Honest limits: a planning estimate from the paces you provide, not medical or coaching advice. Nutrition targets are general endurance bands — practice fueling in training and consult a professional for personal guidance.",sprint:"sprint",olympic:"olympic",half:"half distance",full:"full distance",custom:"custom",total:"total",share:"of total time",carbs:"carbs / h",fluid:"fluid / h",sodium:"sodium / h",gels:"gels (25 g)",bottles:"bottles (750 ml)",energy:"est. energy",swim_exit:"Swim exit",bike_start:"Bike start",bike_end:"Bike end",run_start:"Run start",finish:"Finish",under:"under your goal by",over:"over your goal — find",minutes:"min",nogoal:"No goal set for this race.",fuel_early:"Start fueling in the first 15 minutes on the bike.",negative_split:"Run the second half slightly faster than the first.",salt_hot:"Heat: add sodium and drink to thirst plus schedule.",ice_cooling:"Use ice / cold water at aid stations to cool down.",practice_transitions:"Transitions are free speed — rehearse T1 and T2.",solid_food_bike:"Long race: add some solid food on the bike.",goal_stretch:"Goal is a stretch at these paces — check the longest leg first.",ok:"Plan updated.",err:"Invalid JSON or values."},
pt:{title:"Planejador de Prova de Triatlo",subtitle:"Um anel, três esportes: parciais de natação, ciclismo e corrida com transições, pontos de controle acumulados e plano de nutrição — privado e offline.",swim:"Natação",bike:"Ciclismo",run:"Corrida",transitions:"Transições",checkpoints:"Pontos de controle acumulados",advice:"Dicas para o dia da prova",nutrition:"Plano de nutrição (ciclismo + corrida)",races:"Provas planejadas",try:"Planeje sua prova",tryhint:"Cole JSON como o exemplo ({\"races\":[...]}) com distâncias, ritmos, temperatura e meta, e planeje localmente.",plan:"Planejar",limits:"Limites honestos: estimativa de planejamento a partir dos ritmos que você fornece, não é orientação médica nem de treinador. As metas de nutrição são faixas gerais de endurance — treine a alimentação nos treinos e consulte um profissional para orientação pessoal.",sprint:"sprint",olympic:"olímpico",half:"meia distância",full:"distância longa",custom:"personalizado",total:"total",share:"do tempo total",carbs:"carboidratos / h",fluid:"líquido / h",sodium:"sódio / h",gels:"géis (25 g)",bottles:"garrafas (750 ml)",energy:"energia estimada",swim_exit:"Saída da água",bike_start:"Início do ciclismo",bike_end:"Fim do ciclismo",run_start:"Início da corrida",finish:"Chegada",under:"abaixo da sua meta por",over:"acima da sua meta — encontre",minutes:"min",nogoal:"Sem meta definida para esta prova.",fuel_early:"Comece a se alimentar nos primeiros 15 minutos do ciclismo.",negative_split:"Corra a segunda metade um pouco mais rápido que a primeira.",salt_hot:"Calor: adicione sódio e beba pela sede e pelo relógio.",ice_cooling:"Use gelo / água fria nos postos para resfriar.",practice_transitions:"Transição é tempo grátis — ensaie T1 e T2.",solid_food_bike:"Prova longa: inclua comida sólida no ciclismo.",goal_stretch:"A meta está apertada nesses ritmos — olhe primeiro a perna mais longa.",ok:"Plano atualizado.",err:"JSON ou valores inválidos."},
es:{title:"Planificador de Carrera de Triatlón",subtitle:"Un anillo, tres deportes: parciales de natación, ciclismo y carrera con transiciones, puntos de control acumulados y plan de nutrición — privado y sin conexión.",swim:"Natación",bike:"Ciclismo",run:"Carrera",transitions:"Transiciones",checkpoints:"Puntos de control acumulados",advice:"Consejos para el día de la carrera",nutrition:"Plan de nutrición (ciclismo + carrera)",races:"Carreras planificadas",try:"Planifica tu carrera",tryhint:"Pega JSON como el ejemplo ({\"races\":[...]}) con distancias, ritmos, temperatura y meta, y planifica localmente.",plan:"Planificar",limits:"Límites honestos: una estimación de planificación a partir de los ritmos que aportas, no es consejo médico ni de entrenador. Las metas de nutrición son bandas generales de resistencia — practica la alimentación en los entrenamientos y consulta a un profesional para orientación personal.",sprint:"sprint",olympic:"olímpico",half:"media distancia",full:"larga distancia",custom:"personalizado",total:"total",share:"del tiempo total",carbs:"carbohidratos / h",fluid:"líquido / h",sodium:"sodio / h",gels:"geles (25 g)",bottles:"botellas (750 ml)",energy:"energía estimada",swim_exit:"Salida del agua",bike_start:"Inicio del ciclismo",bike_end:"Fin del ciclismo",run_start:"Inicio de la carrera",finish:"Meta",under:"por debajo de tu meta por",over:"por encima de tu meta — encuentra",minutes:"min",nogoal:"Sin meta definida para esta carrera.",fuel_early:"Empieza a alimentarte en los primeros 15 minutos de ciclismo.",negative_split:"Corre la segunda mitad un poco más rápido que la primera.",salt_hot:"Calor: añade sodio y bebe por sed y por horario.",ice_cooling:"Usa hielo / agua fría en los avituallamientos para enfriarte.",practice_transitions:"La transición es tiempo gratis — ensaya T1 y T2.",solid_food_bike:"Carrera larga: añade algo de comida sólida en el ciclismo.",goal_stretch:"La meta está ajustada a estos ritmos — mira primero la pierna más larga.",ok:"Plan actualizado.",err:"JSON o valores no válidos."}};
let lang=localStorage.getItem("ara1711-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
const C=2*Math.PI*118;
function arc(id,share,offset){const e=document.getElementById(id);
 const len=Math.max(0,(share/100)*C-6);
 e.setAttribute("stroke-dasharray",len+" "+(C-len));
 e.setAttribute("stroke-dashoffset",-offset/100*C);}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang],p=data.plans[sel];
 document.getElementById("racename").textContent=p.race;
 document.getElementById("total").textContent=p.total_clock;
 document.getElementById("ringtotal").textContent=p.total_clock;
 document.getElementById("ringcat").textContent=t[p.category];
 arc("arc-swim",p.swim_share,0);
 arc("arc-bike",p.bike_share,p.swim_share+p.transition_share/2);
 arc("arc-run",p.run_share,p.swim_share+p.transition_share+p.bike_share);
 const gn=document.getElementById("goalnote");
 gn.textContent=p.goal_delta_min===0?t.nogoal:(p.goal_delta_min<0?t.under+" "+Math.abs(p.goal_delta_min).toFixed(1)+" "+t.minutes:t.over+" "+p.goal_delta_min.toFixed(1)+" "+t.minutes);
 const legs=[["swim",p.swim_min,p.swim_share,"#38bdf8"],["transitions",p.t1_min+p.t2_min,p.transition_share,"#94a3b8"],["bike",p.bike_min,p.bike_share,"#a3e635"],["run",p.run_min,p.run_share,"#fb7185"]];
 document.getElementById("splits").innerHTML=legs.map(l=>'<div class="stat"><small>'+t[l[0]]+'</small><b>'+l[1].toFixed(1)+' '+t.minutes+'</b><small>'+l[2].toFixed(1)+'% '+t.share+'</small><div class="bar"><i style="width:'+l[2]+'%;background:'+l[3]+'"></i></div></div>').join("");
 document.getElementById("cps").innerHTML=p.checkpoints.map(c=>'<div class="cp"><small>'+t[c.point]+'</small><b>'+c.clock+'</b></div>').join("");
 document.getElementById("advice").innerHTML=p.advice.map(x=>"<li>"+t[x]+"</li>").join("");
 const nut=[[t.carbs,p.carbs_g_h+" g"],[t.fluid,p.fluid_ml_h+" ml"],[t.sodium,p.sodium_mg_h+" mg"],[t.gels,p.gels],[t.bottles,p.bottles],[t.energy,Math.round(p.energy_kcal)+" kcal"]];
 document.getElementById("nutri").innerHTML=nut.map(n=>'<div class="stat"><small>'+n[0]+'</small><b>'+n[1]+'</b></div>').join("");
 document.getElementById("rows").innerHTML=data.plans.map((r,i)=>'<div class="row'+(i===sel?" sel":"")+'" data-i="'+i+'"><strong>'+r.race+'</strong><span>'+t[r.category]+' · '+r.total_clock+' · '+r.gels+' '+t.gels+'</span></div>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1711-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({races:[{race:"Harbor Sprint",swim_km:0.75,bike_km:20,run_km:5,swim_min_km:18,bike_kmh:32,run_min_km:4.6,t1_min:1.8,t2_min:1.2,weight_kg:72,temp_c:24,goal_min:75}]},null,2);
apply();
</script></body></html>
"##;
