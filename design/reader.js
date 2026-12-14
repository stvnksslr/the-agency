// Browser reader, no server required. Every scene is a capture from the same Bevy shot.
(() => {
  'use strict';
  const $ = id => document.getElementById(id);
  const pages = [...document.querySelectorAll('article.sheet')];
  const jump=$('jump');
  let scrollQueued=false;
  function syncPage(){
    scrollQueued=false;
    let i=0;
    for(let n=1;n<pages.length;n++) if(pages[n].getBoundingClientRect().top<Math.min(205,innerHeight*.38))i=n;
    if(scrollY+innerHeight>=document.documentElement.scrollHeight-10)i=pages.length-1;
    if(document.activeElement!==jump)jump.selectedIndex=i;
    const distance=Math.max(1,document.documentElement.scrollHeight-innerHeight);
    $('reading').style.width=(100*Math.max(0,Math.min(1,scrollY/distance)))+'%';
  }
  const atScroll=()=>{if(!scrollQueued){scrollQueued=true;requestAnimationFrame(syncPage)}};
  jump.addEventListener('change',()=>{location.hash=jump.value;jump.blur();atScroll()});
  window.addEventListener('scroll',atScroll,{passive:true});
  window.addEventListener('load',atScroll);
  window.addEventListener('resize',atScroll);
  window.addEventListener('hashchange',atScroll);
  for(const table of document.querySelectorAll('table')){
    const cols=[...table.querySelectorAll('thead th')].map(cell=>cell.textContent);
    for(const row of table.tBodies[0].rows){
      for(const cell of row.cells)cell.dataset.heading=cols[cell.cellIndex];
    }
  }
  for(const b of document.querySelectorAll('.pinToggle')){
    b.addEventListener('click',()=>{
      const on=b.closest('figure').classList.toggle('showmarks');
      b.setAttribute('aria-pressed',String(on));
      b.textContent=on?'Hide marks':'Show marks';
    });
  }
  const poses=window.agencyPoses;
  if(!poses||poses.length!==25)return;
  const last=poses.length-1;
  const ready=poses.map(({frame})=>{
    const img=new Image(480,270);
    img.src='plates/view-'+String(frame).padStart(2,'0')+'.png';
    return img;
  });
  const control=new Image(480,270);
  control.src='plates/control.png';
  const round=Math.round;
  const reduced=matchMedia('(prefers-reduced-motion: reduce)');
  if(reduced.matches)$('speed').value='0';
  let frame=0,goal=last,handle=0,logged=false;
  const stops=[...document.querySelectorAll('[data-stop]')];
  const pad=n=>String(n).padStart(2,'0');
  const moveMarker=(el,x,y)=>{
    el.style.left=x/480*100+'%';el.style.top=y/270*100+'%';
  };
  function refresh(){
    const m=poses[frame];
    const close=frame===last;
    const which=frame===0?'Survey':close?'Witness':'Approach';
    const compare=close&&$('compare').checked;
    $('exposure').src=(compare?control:ready[frame]).src;
    $('exposure').alt=which+'. '+(compare?'The mirror shows the windows behind the folded umbrella.':frame>=18?'An open canopy resolves behind the tied umbrella.':'The clock, investigator and closed umbrella stay in the room.');
    $('mode').textContent=compare?'Control':which;
    $('phase').value=frame;
    $('framecount').value=pad(frame)+' / 24';
    $('phase').setAttribute('aria-valuetext',which+', frame '+frame+' of 24');
    $('ms').textContent=round(m.ms)+' ms';
    $('pitch').textContent=m.pitch_deg.toFixed(1)+'°';
    $('lens').textContent=round(m.convergence*100)+'%';
    $('pos').textContent=round(m.anchor_x)+', '+round(m.anchor_y);
    moveMarker($('head'),m.head_x,m.head_y);
    moveMarker($('object'),m.anchor_x,m.anchor_y);
    $('locator').hidden=!$('markers').checked;
    $('film').classList.toggle('gray',$('mono').checked);
    $('prevFrame').disabled=frame===0;
    $('nextFrame').disabled=close;
    for(const el of stops)el.setAttribute('aria-pressed',String(+el.dataset.stop===frame));
    $('compare').disabled=!close;
    $('record').disabled=logged||compare||!close;
    $('record').textContent=logged?'Observation filed ✓':'File observation';
    const msg=logged?'Filed · The clasp is shut. The canopy in the mirror is open.':compare?'Comparison view. Restore the canopy to record.':close?'Compare the tied fabric in the stand with the open canopy in the glass.':'Drag the strip or choose a view. Witness unlocks the report.';
    if($('status').textContent!==msg)$('status').textContent=msg;
    $('play').textContent=handle?'Reverse ↔':close?'Return ←':'Move in →';
  }
  function stop(){
    cancelAnimationFrame(handle);handle=0;
  }
  function seek(to){
    stop();frame=Math.max(0,Math.min(last,round(to)));
    if(frame!==last)$('compare').checked=false;
    refresh();
  }
  function move(to){
    stop();goal=to;
    const from=frame;
    const ms=400*Number($('speed').value)*Math.abs(to-from)/last;
    if(!ms){seek(to);return}
    const start=performance.now();
    function tick(t){
      const u=Math.max(0,Math.min(1,(t-start)/ms));
      const n=from+Math.sign(to-from)*Math.floor(u*Math.abs(to-from));
      if(u>=1){seek(to);return}
      if(n!==frame){
        frame=n;
        if(n!==last)$('compare').checked=false;
        refresh();
      }
      handle=requestAnimationFrame(tick);
    }
    handle=requestAnimationFrame(tick);refresh();
  }
  $('phase').addEventListener('input',e=>seek(+e.target.value));
  $('prevFrame').onclick=()=>seek(frame-1);
  $('nextFrame').onclick=()=>seek(frame+1);
  for(const el of stops)el.onclick=()=>seek(+el.dataset.stop);
  $('play').onclick=()=>move(handle?last-goal:frame===last?0:last);
  for(const k of ['markers','mono','compare'])$(k).onchange=refresh;
  $('record').onclick=()=>{if(frame===last&&!$('compare').checked){logged=true;refresh()}};
  $('speed').onchange=()=>{if(handle)move(goal)};
  document.addEventListener('visibilitychange',()=>{if(document.hidden){stop();refresh()}});
  refresh();syncPage();
})();
