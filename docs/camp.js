(() => {
  const views = [
    ['spit', 'The first meal', 'Fit a split-log spit to the fire and hang a portion of meat. Come back after 16 seconds of heat, or leave a second portion in a smoking basket to preserve it.', 'The castaway beside a cooking fire on the beach'],
    ['hood', 'Shelter from rain', 'A shower interrupts an exposed fire. Fit a rain hood over the same fire as the spit. A roof also keeps your cot dry when you sleep until morning.', 'A roof on timber posts over the fire'],
    ['picker', 'Line up a piece', 'Use both sticks to walk and aim while browsing plans with the D-pad. A green preview means you can place the piece. Red means the site or your supplies need attention.', 'Controller plans showing the green placement preview'],
    ['fall', 'On the way down', 'The split widens with each hit. A falling trunk can catch a neighboring tree and bring it down too. Keep a seed to replant the grove.', 'A palm falling over a sandy beach'],
    ['lock', 'Above the tide line', 'Watch for boars along the grass above the beach. Press the right stick to lock on. A roll costs 28 stamina. Collect meat and hide after an encounter.', 'A boar and its target indicator beside the ocean'],
    ['hop', 'Back to shore', 'Tap Jump at the surface to rise above the water. Head for a low bank or the edge of your pier. Switch perspective with D-pad up or F1.', 'The castaway swimming toward shallow water']
  ]
  const el = id => document.getElementById(id)
  const tabs = Array.from(document.querySelectorAll('[data-camp]'))
  el('campName').setAttribute('aria-live', 'polite')
  function show(i) {
    const [file,title,description,alt] = views[i]
    const src = 'camp/' + file + '.png'
    el('campFull').href = src
    el('campImage').src = src
    el('campImage').alt = alt
    el('campName').textContent = title
    el('campCaption').textContent = description
    el('campSeed').textContent = 'Seed ' + (file === 'fall' ? '405' : '2036')
    tabs.forEach((t,j) => t.setAttribute('aria-pressed', String(i===j)))
  }
  tabs.forEach((tab,i) => {
    tab.addEventListener('click', () => show(i))
    tab.addEventListener('keydown', e => {
      if (!(e.key === 'ArrowRight' || e.key === 'ArrowLeft')) return
      e.preventDefault()
      const next = (i + (e.key === 'ArrowRight' ? 1 : -1) + tabs.length) % tabs.length
      tabs[next].focus()
      show(next)
    })
  })
})()
