"use strict";
(() => {
  const $ = id => document.getElementById(id);
  const study = JSON.parse($("dataset").textContent);
  const metrics = {
    p50: ["Median call time", "µs"], p95: ["95th percentile", "µs"],
    peak: ["Peak requested memory", "B"], allocs: ["Allocation calls", "calls"]
  };
  const labels = study.names;
  const order = Object.keys(labels);
  const paired = study.rows.some(w => w.pair);
  const panel = document.querySelector(".panel");
  let active = "matmul_128_f64", view = "explore", metric = "p50";
  let sort = "", descending = false;
  function tag(type, text, cls) {
    const node = document.createElement(type);
    if (text !== undefined) node.textContent = text;
    if (cls) node.className = cls;
    return node;
  }
  const format = (v, digits = 3) => v == null ? "—" :
    v.toLocaleString("en-US", {maximumFractionDigits: digits});
  const scale = v => metric === "p50" || metric === "p95" ? v / 1000 : v;
  const cell = v => v == null ? "—" : format(scale(v));
  const pct = ratio => (ratio>1 ? "+" : "") + format((ratio-1)*100, 2) + "%";
  const direction = pair => pair.high<1 ? "Lower latency" : pair.low>1 ? "Higher latency" : "Inconclusive";
  $("host").textContent = study.cpu + "   ·   Linux   ·   Rust " + study.rust + "   ·   " + study.day;
  $("packages").textContent = Object.entries(study.libraries).map(([k,v])=>labels[k]+" "+v).join("   ·   ") + "   ·   OpenBLAS";
  $("caveat").textContent = "Shared host. Treat peer medians as observations, especially near ties." +
    (paired ? " Release intervals resample nine fresh process pairs. No adjustment for multiple tests." : "");
  for (const [label, value] of [["Workloads",study.rows.length],["Peers",study.peers.length],["Results",study.total]]) {
    const div = tag("div");
    div.append(tag("dt",label),tag("dd",value));
    $("counts").append(div);
  }
  for (const group of new Set(study.rows.map(w=>w.group))) {
    $("group").append(tag("option",group));
  }
  $("versions").hidden = !paired;

  function filtered() {
    const terms = $("search").value.toLowerCase().trim().split(/\s+/);
    return study.rows.filter(w=>{
      const text = [w.id,w.title,w.size,w.dtype,w.group,...Object.keys(w.values).map(k=>labels[k])].join(" ").toLowerCase();
      return (!$("group").value || $("group").value===w.group) &&
        (!$("dtype").value || $("dtype").value===w.dtype) &&
        (view!=="versions" || w.pair) && terms.every(t=>text.includes(t));
    });
  }

  function show(w) {
    const dst = $("detail");
    dst.replaceChildren(tag("p",w.group,"eyebrow"),tag("h2",w.title),tag("p",w.size+"  ·  "+w.dtype,"shape"));
    const heading = tag("div",undefined,"row-top measure");
    heading.append(tag("b",metrics[metric].join(" · ")),tag("span","Relative to Kernix"));
    dst.append(heading);
    const values = Object.entries(w.values).map(([k,v])=>[k,v[metric]]);
    const measured = values.filter(([,v])=>v!=null).sort((a,b)=>a[1]-b[1]);
    const maximum = Math.max(0,...measured.map(([,v])=>v));
    const base = w.values.kernix[metric];
    for (const [key,value] of measured) {
      const cls = key==="kernix"?"k":study.peers.includes(key)?"":"alt";
      const bar = tag("div",undefined,"bar "+cls);
      const track = tag("div",undefined,"track");
      track.setAttribute("aria-hidden","true");
      const fill = tag("i");
      fill.style.width = (maximum===0?0:100*value/maximum)+"%";
      track.append(fill);
      const ratio=base?value/base:0;
      const multiple = key==="kernix"?"Base":base===0?"—":ratio>0&&ratio<0.001?"<0.001×":
        (ratio!==1&&format(ratio)==="1"?"≈":"")+format(ratio)+"×";
      bar.append(tag("span",labels[key]),track,tag("span",cell(value)),tag("span",multiple,"factor"));
      dst.append(bar);
    }
    const note = tag("div",undefined,"annotation");
    const peer = measured.find(([k])=>study.peers.includes(k));
    let text = "Kernix only. No matching external measurement.";
    if (peer) {
      const [k,v] = peer;
      if (base===v) text="Kernix and "+labels[k]+" share the lowest recorded value.";
      else if (v===0) text=labels[k]+" recorded zero. A relative difference is undefined.";
      else {
        const amount = Math.abs(base/v-1)*100;
        const percent = amount<.1 ? "<0.1%" : format(amount,1)+"%";
        text="Kernix recorded "+percent+(base<v?" less":" more")+
          (metric==="peak"?" peak memory":metric==="allocs"?" allocation activity":" time")+" than "+labels[k]+
          ", the lowest measured external peer.";
      }
    }
    note.append(tag("p",text),tag("p",w.contract,"note"));
    const unavailable = values.filter(([,v])=>v==null).map(([k])=>labels[k]);
    if (unavailable.length) note.append(tag("p","No Rust allocator data for "+unavailable.join(", ")+".","note"));
    dst.append(note);
    if (w.pair) {
      const box = tag("div",undefined,"comparison"), p=w.pair;
      box.append(tag("b","Median latency vs 0.14.0   "+pct(p.ratio)),
        tag("span","95% interval "+pct(p.low)+" to "+pct(p.high)+"   ·   "+direction(p)));
      dst.append(box);
    }
  }

  function choose(w, jump) {
    active=w.id;
    if (jump) {
      view="explore";
      render();
      const selected=$("list").querySelector('[aria-current=true]');
      const control = selected.offsetParent ? selected : $("pick");
      control.focus({preventScroll:true});
      control.scrollIntoView({block:"nearest"});
    } else {
      for (const btn of $("list").querySelectorAll(".task")) {
        btn.setAttribute("aria-current",String(btn.dataset.key===active));
      }
      show(w);
    }
  }

  function list(rows) {
    const dst=$("list");
    dst.replaceChildren();
    $("pick").replaceChildren();
    for (const w of rows) {
      const option=tag("option",w.title+" · "+w.size+" · "+w.dtype);
      option.value=w.id;
      option.selected=w.id===active;
      $("pick").append(option);
    }
    let group;
    for (const w of rows) {
      if (group!==w.group) {group=w.group;dst.append(tag("h3",group));}
      const item=tag("button",w.title,"task");
      item.dataset.key=w.id;
      item.append(tag("small",w.size+" · "+w.dtype));
      item.setAttribute("aria-current", String(w.id===active));
      item.addEventListener("click",()=>choose(w,false));
      dst.append(item);
    }
    const target=dst.querySelector('[aria-current=true]');
    const dy=target.getBoundingClientRect().top-dst.getBoundingClientRect().top;
    if (dy<0 || dy+target.offsetHeight>dst.clientHeight) dst.scrollTop+=dy-dst.clientHeight*.38;
  }

  function matrix(rows) {
    const versions = view==="versions";
    const cols = versions ? ["title","ratio","low","high","trend"] : ["title",...order];
    const value=(w,key)=>key==="title"?w.title:key==="trend"?direction(w.pair):
      versions?w.pair[key]:w.values[key]?.[metric];
    const headings = {title:"Workload",ratio:"Change",low:"95% low",high:"95% high",trend:"Interval"};
    const table=tag("table"), header=tag("tr");
    table.append(tag("caption",versions?
      "0.14.1 vs 0.14.0. Negative changes indicate lower latency. Select a workload to compare peers.":
      metrics[metric].join(" · ")+". Lowest measured value shaded. Dashes indicate missing data. Select a heading to sort."));
    for (const key of cols) {
      const h=tag("th");
      h.scope="col";
      const selected=key===sort;
      if (selected) h.setAttribute("aria-sort",descending?"descending":"ascending");
      const button=tag("button",(headings[key]||labels[key])+(selected?(descending?" ↓":" ↑"):" ↕"),selected?"sorting":"");
      button.addEventListener("click",()=>{
        descending=key===sort?!descending:false;
        sort=key;
        matrix(filtered());
        $("table").querySelector(".sorting").focus({preventScroll:true});
      });
      h.append(button);header.append(h);
    }
    const head=tag("thead"), body=tag("tbody");
    head.append(header);table.append(head,body);
    if (sort) rows.sort((a,b)=>{
      const x=value(a,sort),y=value(b,sort);
      if (x==null||y==null) return Number(x==null)-Number(y==null);
      return (descending?-1:1)*(typeof x==="string"?x.localeCompare(y):x-y);
    });
    for (const w of rows) {
      const tr=tag("tr"), name=tag("th"), jump=tag("button",w.title,"jump");
      name.scope="row";
      jump.append(tag("small",w.size+" · "+w.dtype));
      jump.addEventListener("click",()=>choose(w,true));
      name.append(jump);tr.append(name);
      const options=cols.slice(1).map(key=>value(w,key));
      const known=options.filter(v=>typeof v==="number");
      for (const v of options) {
        const best=!versions&&known.length>1&&v===Math.min(...known);
        tr.append(tag("td",versions?(typeof v==="string"?v:pct(v)):cell(v),best?"best":""));
      }
      body.append(tr);
    }
    $("table").replaceChildren(table);
  }

  function render() {
    const rows=filtered(), solo=view==="explore";
    if (!rows.some(r=>r.id===active)&&rows.length) active=rows[0].id;
    for (const b of document.querySelectorAll(".tabs button")) b.setAttribute("aria-pressed",String(view===b.id));
    for (const b of document.querySelectorAll("[data-metric]")) b.setAttribute("aria-pressed",String(metric===b.dataset.metric));
    panel.classList.toggle("wide",!solo);
    $("found").textContent=rows.length+" of "+study.rows.length+" workloads";
    $("empty").hidden=rows.length>0;
    $("list").hidden=!solo||!rows.length;
    $("pick").hidden=!solo||!rows.length;
    $("detail").hidden=!solo||!rows.length;
    $("table").hidden=solo||!rows.length;
    document.querySelector(".metrics").hidden=view==="versions";
    if (!rows.length) return;
    if (solo) {list(rows);show(rows.find(r=>r.id===active));}
    else matrix(rows);
  }
  for (const b of document.querySelectorAll(".tabs button")) b.addEventListener("click",()=>{view=b.id;sort="";render();});
  for (const b of document.querySelectorAll("[data-metric]")) b.addEventListener("click",()=>{metric=b.dataset.metric;render();});
  $("pick").addEventListener("change",()=>{active=$("pick").value;render();});
  for (const id of ["search","dtype","group"]) $(id).addEventListener("input",render);
  for (const id of ["reset","clear"]) $(id).addEventListener("click",()=>{
    for (const input of ["search","group","dtype"]) $(input).value="";
    render();$("search").focus();
  });
  $("csv").addEventListener("click",()=>{
    const blob=new Blob([document.getElementById("csvData").textContent],{type:"text/csv;charset=utf-8"});
    const link=document.createElement("a");
    link.href=URL.createObjectURL(blob);
    link.download="kernix-"+study.version+"-results.csv";
    link.click();
    setTimeout(()=>URL.revokeObjectURL(link.href),1000);
  });
  render();
})();
