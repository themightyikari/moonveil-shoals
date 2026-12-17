'use strict'
;(() => {
  const id = key => document.getElementById(key)
  const tour = id('tour')
  const stops = [...document.querySelectorAll('[data-stop]')]
  stops.forEach(button => button.onclick = () => {
    tour.currentTime = Number(button.dataset.stop)
    tour.play().catch(() => {})
  })
  tour.addEventListener('timeupdate', () => {
    stops.forEach((b, i) => {
      b.setAttribute('aria-pressed', Number(b.dataset.stop) <= tour.currentTime &&
        (!stops[i+1] || Number(stops[i+1].dataset.stop) > tour.currentTime))
    })
  })
  const films = [...document.querySelectorAll('main video')]
  films.forEach(v => v.addEventListener('play', () => {
    for (const other of films) if (other !== v) other.pause()
  }))
  const rooms = [
    ['baker-close','Bakery','Honeycrust','The baker stands between the bread racks and the stove. Come back after dark and the shop has closed for the day.','The baker in a green bodice and a pleated linen cap'],
    ['house','Home','Your room','The bed is yours. Store the things you would hate to lose in the chest under the window. The armour stand opens your equipment.','The furnished room the player starts in'],
    ['vista-forge','Forge','The smithy','Bring iron ore and charcoal to the forge. The smith has a bed close enough to keep an eye on the furnace.','The smith at a glowing hearth'],
    ['brewhouse','Brewery','The brewhouse','Look for the casks and the copper vessels. Check the Brew tab to see which ingredients you can put to work.','Brewing equipment beside the arched doorway'],
    ['gemologist','Jeweller','The lapidary','Buy rough gems here, then cut a stone and make a socket for it. Leave room in your bag for the next find.','Gemstones and tools laid out by the window'],
    ['enchanting','Magic','The study','The stained glass is easy to spot from the lane. Inside, a book lies open on the enchanting table.','An open grimoire under stained glass windows'],
    ['garden','Garden','Kitchen garden','Behind the walls, a pair of raised beds flank the path. The enclosure is built from pieces you can use in your own garden.','Raised beds in the walled garden'],
    ['cathedral','Cathedral','The bell tower','Look up from the market. The rose window and stone tower make a useful landmark when you lose your bearings.','The cathedral tower above the tiled roofs']
  ]
  const buttons = rooms.map(([src,label], i) => {
    const b = document.createElement('button')
    const img = document.createElement('img')
    img.src = 'gullwatch/' + src + '.png'
    img.alt = ''
    img.loading = 'lazy'
    b.append(img, label)
    b.onclick = () => show(i)
    id('directory').appendChild(b)
    return b
  })
  let active = 0
  function show(i) {
    active = (i + rooms.length) % rooms.length
    const [src,,title,note,alt] = rooms[active]
    id('room').src = id('room-full').href = 'gullwatch/' + src + '.png'
    id('room').alt = alt
    id('location').textContent = title
    id('activity').textContent = note
    id('folio').textContent = '0' + (active+1) + ' / 08'
    buttons.forEach((b, j) => b.setAttribute('aria-pressed', String(active === j)))
  }
  id('prev').onclick = () => show(active-1)
  id('next').onclick = () => show(active+1)
  id('directory').onkeydown = e => {
    if (!['ArrowRight', 'ArrowLeft'].includes(e.key)) return
    e.preventDefault()
    show(active + (e.key === 'ArrowRight' ? 1 : -1))
    buttons[active].focus()
  }
  show(0)
  const sun=id('sun')
  function reveal() {
    sun.parentElement.style.setProperty('--split', sun.value+'%')
    sun.setAttribute('aria-valuetext', sun.value+' percent daylight')
  }
  sun.oninput = reveal
  reveal()
})()
