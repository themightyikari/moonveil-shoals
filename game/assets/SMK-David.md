# Head of David in Marble Court

The model comes from [Statens Museum for Kunst, the National Gallery of Denmark](https://open.smk.dk/en/artwork/image/KAS2232). Its Royal Cast Collection holds the 1890 plaster cast *Davids hoved*, after Michelangelo Buonarroti, inventory KAS2232.

The [museum's published scan on Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Michelangelo_Buonarroti,_Hoved_fra_statuen_af_David,_,_KAS2232,_Statens_Museum_for_Kunst,_3D_model.stl) carries the [Creative Commons CC0 dedication](https://creativecommons.org/publicdomain/zero/1.0/). The [collection record](https://api.smk.dk/api/v1/art/?object_number=KAS2232) marks the object as public domain.

Moonveil converts the STL to indexed, Y-up geometry. The conversion welds duplicate positions, orients faces, reconstructs area-weighted normals and adds a cavity estimate from three sampling radii. The aquarium enlarges the head and gives the plaster surface the appearance of weathered marble. The surrounding masonry, patina and placement are fictional.

The original STL has SHA-1 `ead5fae70be51dfc883a232ffd633ec236967c4a`. The embedded asset `cast.bin` has SHA-256 `4d8a4c063a090005150ca0b30fb283c371fdedb951efd36da5edd729173afb64a`. It contains 541,681 vertices and 1,083,370 triangles. All values are little-endian. Two u32 counts precede seven f32 values per vertex (position, normal, cavity) and three u32 indices per face.
