'use strict';
const byId = id => document.getElementById(id)
const sites = [
  [
    "Lagoon",
    "Flood channels",
    0,
    "The current carries loose leaves between the grass banks. Wait just above the sand and watch the young fish leave cover to feed."
  ],
  [
    "Mid-Pacific",
    "Feeding fronts",
    9,
    "Look for translucent chains of salps against the blue. Sardines cross the current in waves. A dolphin approaching from the side can split the school."
  ],
  [
    "Kelp",
    "Raft edges",
    20,
    "Slide under the torn fronds at the surface. Small fish move between patches of shade while larger animals patrol the edges."
  ],
  [
    "Ember",
    "Cold margins",
    30,
    "Look past the glowing vents. Cooler chimneys have pale shell beds around their feet. Scavengers work the slope between them."
  ],
  [
    "Moonveil",
    "Twilight chambers",
    39,
    "Swim between the shelves and stop under the hanging lights. The glow follows small fish as they pass through the opening."
  ],
  [
    "Ruins",
    "Silted courtyards",
    49,
    "Follow the remains of a wall to the arch. The gaps between broken columns make good places to watch fish slip in and out of cover."
  ],
  [
    "Abyss",
    "Whale falls",
    59,
    "Follow the backbone toward the skull. Scavengers gather in the shelter of the ribs and pick through the sediment at their base."
  ]
]
const positions = {"405":[[-790.77,-2.95,366.28],[-506.17,-14.14,-428.84],[-802.78,-3.76,-451.91],[-912.28,-17.75,42.63],[-705.84,-15.94,494.39],[-786.95,-15.17,-15.9],[94.76,-98.32,-954.11]],"2036":[[-358.11,-1.55,-1.18],[-362.87,-14.22,517.11],[88.37,-3.76,783.5],[110.32,-7.06,-454.69],[-68.88,-8.52,702.12],[-632.18,-22.46,717.53],[-957.9,-86.12,-512.04]],"693417":[[-371.16,-1.55,856.53],[-258.04,-13.51,554.38],[108.12,-3.76,-237.51],[77.26,-23.54,-286.99],[-409.45,-38.27,-867.53],[440.97,-17.01,99.79],[-952.39,-81.55,-461.43]]}
const worlds = [...document.querySelectorAll('[data-seed]')]
const habitats = [...document.querySelectorAll('[data-pick]')]
const chapters = [...document.querySelectorAll('[data-sec]')]
const movie=byId('dive'), reel=byId('sea'), switcher=byId('quiet')
let seed='693417', selected=4
function visit(world,i,writeLink=true) {
  if (!Object.hasOwn(positions,world)||!Number.isInteger(i)||i<0||i>=sites.length) return
  seed=world
  selected=i
  const [area,name,,note]=sites[i], [x,y,z]=positions[seed][i]
  const file=n=>'atlas/site-'+seed+'-'+n+'.webp'
  byId('view').src=byId('full').href=file(i)
  byId('view').alt=area+' · '+name+', seed '+seed
  byId('name').textContent=name
  byId('reef').textContent=area+'  /  '+seed
  byId('story').textContent=note
  byId('pos').textContent='X '+Math.round(x)+' · Z '+Math.round(z)
  byId('depth').textContent=(-y).toFixed(1)+' m'
  byId('map').replaceChildren(...positions[seed].map(([a,,b],n)=>{
    let dot=document.createElement('i')
    dot.style.left=(50+a/21)+'%'
    dot.style.top=(50+b/21)+'%'
    dot.className=n===i?'on':''
    dot.title=sites[n][0]
    return dot
  }))
  worlds.forEach(b=>b.setAttribute('aria-pressed',b.dataset.seed===seed))
  habitats.forEach((b,n)=>{
    b.setAttribute('aria-pressed',n===i)
    b.querySelector('img').src=file(n)
  })
  const path='#site/'+world+'/'+i
  byId('perma').href=path
  if(writeLink && location.hash!==path)history.replaceState(null,'',path)
}
function fromLink() {
 const m=location.hash.match(/^#site\/(693417|405|2036)\/([0-6])$/)
 if(m){visit(m[1],Number(m[2]),false); byId('atlas').scrollIntoView()}
}
visit(seed,selected,false)
fromLink()
window.addEventListener('hashchange',fromLink)
worlds.forEach(b=>b.onclick=()=>visit(b.dataset.seed,selected))
habitats.forEach((b,n)=>b.onclick=()=>{
  visit(seed,n)
  if(innerWidth<761)document.querySelector('.chooser').scrollIntoView()
})
byId('surprise').onclick=()=>{
 const idx=worlds.findIndex(w=>w.dataset.seed===seed)*7+selected
 const target=(idx+1+Math.floor(Math.random()*20))%21
 visit(worlds[Math.floor(target/7)].dataset.seed,target%7)
}
function playFrom(t){
 movie.currentTime=t
 movie.play().catch(()=>{})
}
byId('watch').onclick=()=>byId('tour').play().catch(()=>{})
chapters.forEach(b=>b.onclick=()=>playFrom(Number(b.dataset.sec)))
function markChapter(){chapters.forEach((b,n)=>b.setAttribute('aria-pressed',Number(b.dataset.sec)<=movie.currentTime&&(!chapters[n+1]||Number(chapters[n+1].dataset.sec)>movie.currentTime)))}
movie.ontimeupdate=markChapter
markChapter()
const surface=document.querySelector('#surface video')
movie.onplay=()=>surface.pause()
surface.onplay=()=>movie.pause()
const motion=matchMedia('(prefers-reduced-motion: reduce)')
let enabled=!motion.matches,visible=true
function update(){
 if(enabled&&visible&&!document.hidden){
   if(!reel.hasAttribute('src'))reel.src=reel.dataset.src
   reel.play().catch(()=>{switcher.textContent='Play reel'})
 }else reel.pause()
 switcher.textContent=enabled?'Pause reel':'Play reel'
}
switcher.hidden=false
switcher.onclick=()=>{enabled=reel.paused; update()}
motion.onchange=()=>{enabled=!motion.matches;update()}
document.addEventListener('visibilitychange',update)
new IntersectionObserver(entries=>{visible=entries[0].isIntersecting;update()}).observe(reel)
reel.ontimeupdate=()=>{
 const labels=['Gullwatch','Spice market','Vent field','Reef shelf','Above the headland']
 byId('place').textContent=labels[Math.min(4,Math.floor(reel.currentTime/4))]
 document.querySelector('.bar div').style.width=(100*reel.currentTime/20)+'%'
}
