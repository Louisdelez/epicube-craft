# Le recensement des mods Minecraft

> Relevé du 1er janvier 2027, sur les deux grands sites : Modrinth et CurseForge, pour tous les chargeurs. Il dit ce qui existe, comment
> nous avons choisi, et ce que nous n'avons pas lu. Retour au [plan](../plan-mods.md).

## Combien il y en a

- **Modrinth** : 82 098 mods, tous relevés par son interface publique. 2 171 dépassent le million de téléchargements, 6 535 les cent mille,
  17 365 les dix mille.
- **CurseForge** : 256 772 projets, dont 167 898 mods. Le site refuse les programmes ; nous avons donc lu son index public sur
  [modpackindex.com](https://www.modpackindex.com).
- Un même mod est souvent sur les deux sites. Nous les avons rapprochés par leur lien, puis par leur nom.

### Par chargeur, sur Modrinth

| Chargeur | Mods |
|---|---:|
| Fabric | 50 567 |
| Forge | 37 218 |
| NeoForge | 33 427 |
| Quilt | 11 190 |
| Anciens chargeurs (Babric, Ornithe, Legacy Fabric, ModLoader, Rift, LiteLoader) | 1 220 |

Un mod peut servir plusieurs chargeurs : la somme dépasse donc le total. Le chargeur ne change rien pour nous, car nous reprenons l'idée et
la loi, pas le code.

## Par famille, hors de la suite Create

| Famille | Modrinth | dont plus de 100 000 | CurseForge | dont plus de 100 000 | de ceux-là, absents de Modrinth |
|---|---:|---:|---:|---:|---:|
| Machines et automates | 4 327 | 247 | 13 331 | 1 061 | 464 |
| Énergie | 1 770 | 126 | 6 390 | 600 | 289 |
| Nourriture, cuisine, champs | 4 373 | 383 | 13 502 | 1 251 | 526 |
| Véhicules et trains | 1 321 | 129 | 4 866 | 404 | 194 |
| Espace | 840 | 57 | 2 969 | 208 | 97 |
| Corps et survie | 1 532 | 88 | 5 041 | 318 | 123 |
| Climat, roches, arbres, eau | 1 667 | 157 | 5 590 | 448 | 195 |
| Artisanat et arts | 5 402 | 484 | 18 083 | 1 778 | 716 |
| Sciences, calcul, ordinateurs | 1 989 | 118 | 6 423 | 460 | 220 |
| Réalisme et âges anciens | 1 643 | 177 | 6 463 | 718 | 394 |
| Commerce, villages, courrier | 3 693 | 279 | 12 551 | 919 | 405 |

Les familles se trient par mots clés, dans le titre et le résumé. Elles se recouvrent, et un mot peut tromper : ce sont des filets, pas des
comptes exacts. La suite Create est comptée [à part](suite-create.md).

## Comment nous avons choisi

1. Chaque famille a été lue en liste, des plus téléchargés aux plus petits.
2. On a gardé ce qui imite le monde réel : une machine, une matière, un métier, un corps, un climat. Le reste (magie, monstres, armes de
   fantaisie, réglages d'écran) est sorti.
3. Pour ceux-là, on a pris le code public : environ 540 dépôts, dont aucun n'a été lancé. Les plus utiles ont été lus de près ; pour les
   autres, les classes qui portent un mécanisme, ou seulement leurs réglages. Chaque audit le dit, mod par mod.
4. Dans chaque mod, on a cherché le mécanisme et ses nombres, puis la vraie loi, puis ce que notre jeu fait déjà.
5. Un mécanisme n'est repris que si une loi réelle le porte. Sinon, l'audit donne son vrai remplaçant.

## Les mods cités dans les lots

| Mod | Lots |
|---|---|
| Absolute Kinematics | [MO26](03-deplacer-trier-commander.md#mo26) |
| Ad Astra | [MO65](08-espace.md#mo65), [MO68](08-espace.md#mo68), [MO70](08-espace.md#mo70), [MO71](08-espace.md#mo71), [MO73](08-espace.md#mo73) |
| Advanced Rocketry | [MO65](08-espace.md#mo65), [MO67](08-espace.md#mo67), [MO70](08-espace.md#mo70), [MO71](08-espace.md#mo71), [MO72](08-espace.md#mo72) |
| Aerodynamics4MC | [MO61](07-vehicules.md#mo61) |
| AgriCraft | [MO78](09-cuisine-et-vivant.md#mo78), [MO80](09-cuisine-et-vivant.md#mo80) |
| AmbientSounds | [MO90](11-monde-dehors.md#mo90) |
| Antique Atlas | [MO87](10-savoir-et-metiers.md#mo87) |
| Applied Energistics | [MO28](03-deplacer-trier-commander.md#mo28), [MO51](06-grande-industrie.md#mo51) |
| Aquaculture | [MO79](09-cuisine-et-vivant.md#mo79) |
| Astronautics | [MO69](08-espace.md#mo69) |
| Audio Player | [MO82](10-savoir-et-metiers.md#mo82) |
| Automobility | [MO56](07-vehicules.md#mo56), [MO57](07-vehicules.md#mo57) |
| Bakery | [MO74](09-cuisine-et-vivant.md#mo74) |
| BiblioCraft | [MO83](10-savoir-et-metiers.md#mo83) |
| Big Tires | [MO57](07-vehicules.md#mo57) |
| Bits 'n' Tracks | [MO37](05-rails-et-trains.md#mo37) |
| Blocks & Bogies | [MO07](01-mecanique.md#mo07) |
| Botany Pots | [MO78](09-cuisine-et-vivant.md#mo78) |
| Bountiful Fares | [MO77](09-cuisine-et-vivant.md#mo77) |
| Breezy | [MO61](07-vehicules.md#mo61) |
| Brewery | [MO75](09-cuisine-et-vivant.md#mo75) |
| Brewin' and Chewin' | [MO75](09-cuisine-et-vivant.md#mo75) |
| CalcMod | [MO84](10-savoir-et-metiers.md#mo84) |
| Camera Mod | [MO82](10-savoir-et-metiers.md#mo82) |
| Camerapture | [MO82](10-savoir-et-metiers.md#mo82) |
| CC: Tweaked | [MO81](10-savoir-et-metiers.md#mo81) |
| CisternWorks | [MO54](06-grande-industrie.md#mo54) |
| Climbable Ropes | [MO31](04-lever-creuser-batir.md#mo31) |
| Clockwork | [MO04](01-mecanique.md#mo04), [MO09](01-mecanique.md#mo09), [MO31](04-lever-creuser-batir.md#mo31), [MO64](07-vehicules.md#mo64) |
| Cold Sweat | [MO19](02-travailler-la-matiere.md#mo19), [MO52](06-grande-industrie.md#mo52) |
| Compact Machines | [MO29](03-deplacer-trier-commander.md#mo29) |
| ComputerCraft | [MO25](03-deplacer-trier-commander.md#mo25) |
| Control Craft | [MO26](03-deplacer-trier-commander.md#mo26), [MO62](07-vehicules.md#mo62) |
| Cooking for Blockheads | [MO77](09-cuisine-et-vivant.md#mo77) |
| Cosmic Horizons | [MO71](08-espace.md#mo71) |
| Cosmonautics | [MO66](08-espace.md#mo66) |
| Crafts & Additions | [MO15](02-travailler-la-matiere.md#mo15), [MO53](06-grande-industrie.md#mo53) |
| Create | [MO01](01-mecanique.md#mo01), [MO02](01-mecanique.md#mo02), [MO03](01-mecanique.md#mo03), [MO04](01-mecanique.md#mo04), [MO05](01-mecanique.md#mo05), [MO06](01-mecanique.md#mo06), [MO07](01-mecanique.md#mo07), [MO08](01-mecanique.md#mo08), [MO09](01-mecanique.md#mo09), [MO11](02-travailler-la-matiere.md#mo11), [MO12](02-travailler-la-matiere.md#mo12), [MO13](02-travailler-la-matiere.md#mo13), [MO15](02-travailler-la-matiere.md#mo15), [MO17](02-travailler-la-matiere.md#mo17), [MO18](02-travailler-la-matiere.md#mo18), [MO19](02-travailler-la-matiere.md#mo19), [MO21](03-deplacer-trier-commander.md#mo21), [MO22](03-deplacer-trier-commander.md#mo22), [MO24](03-deplacer-trier-commander.md#mo24), [MO25](03-deplacer-trier-commander.md#mo25), [MO26](03-deplacer-trier-commander.md#mo26), [MO27](03-deplacer-trier-commander.md#mo27), [MO28](03-deplacer-trier-commander.md#mo28), [MO29](03-deplacer-trier-commander.md#mo29), [MO32](04-lever-creuser-batir.md#mo32), [MO33](04-lever-creuser-batir.md#mo33), [MO34](04-lever-creuser-batir.md#mo34), [MO35](04-lever-creuser-batir.md#mo35), [MO36](04-lever-creuser-batir.md#mo36), [MO37](05-rails-et-trains.md#mo37), [MO39](05-rails-et-trains.md#mo39), [MO40](05-rails-et-trains.md#mo40), [MO60](07-vehicules.md#mo60), [MO74](09-cuisine-et-vivant.md#mo74), [MO76](09-cuisine-et-vivant.md#mo76), [MO80](09-cuisine-et-vivant.md#mo80), [MO81](10-savoir-et-metiers.md#mo81), [MO83](10-savoir-et-metiers.md#mo83), [MO84](10-savoir-et-metiers.md#mo84), [MO88](10-savoir-et-metiers.md#mo88) |
| Create Big Cannons | [MO14](02-travailler-la-matiere.md#mo14) |
| Create Danger Close | [MO85](10-savoir-et-metiers.md#mo85) |
| Create Irrigation | [MO54](06-grande-industrie.md#mo54) |
| Create Ratatouille | [MO50](06-grande-industrie.md#mo50) |
| Create Sifter | [MO12](02-travailler-la-matiere.md#mo12) |
| Create Wells | [MO54](06-grande-industrie.md#mo54) |
| Create: Aeronautics | [MO30](04-lever-creuser-batir.md#mo30), [MO31](04-lever-creuser-batir.md#mo31), [MO58](07-vehicules.md#mo58), [MO63](07-vehicules.md#mo63), [MO64](07-vehicules.md#mo64) |
| Create: Air Quality | [MO91](11-monde-dehors.md#mo91) |
| Create: Apparel | [MO20](02-travailler-la-matiere.md#mo20) |
| Create: Aquaeductus | [MO54](06-grande-industrie.md#mo54) |
| Create: Avionics | [MO62](07-vehicules.md#mo62), [MO66](08-espace.md#mo66) |
| Create: boiler room | [MO47](06-grande-industrie.md#mo47) |
| Create: Cafe | [MO77](09-cuisine-et-vivant.md#mo77) |
| Create: Cams & Drums | [MO85](10-savoir-et-metiers.md#mo85) |
| Create: Cardan Shafts | [MO04](01-mecanique.md#mo04) |
| Create: Central Kitchen | [MO76](09-cuisine-et-vivant.md#mo76), [MO77](09-cuisine-et-vivant.md#mo77) |
| Create: Chemistry | [MO49](06-grande-industrie.md#mo49) |
| Create: Compact Gearbox | [MO06](01-mecanique.md#mo06) |
| Create: Computer Ages | [MO85](10-savoir-et-metiers.md#mo85) |
| Create: Connected | [MO03](01-mecanique.md#mo03), [MO05](01-mecanique.md#mo05), [MO08](01-mecanique.md#mo08) |
| Create: Construction Robots | [MO26](03-deplacer-trier-commander.md#mo26), [MO36](04-lever-creuser-batir.md#mo36) |
| Create: Cosmonautics | [MO68](08-espace.md#mo68), [MO72](08-espace.md#mo72) |
| Create: Cotton | [MO20](02-travailler-la-matiere.md#mo20) |
| Create: Crafts & Additions | [MO48](06-grande-industrie.md#mo48) |
| Create: Cryogenics | [MO52](06-grande-industrie.md#mo52) |
| Create: Deep Seas | [MO59](07-vehicules.md#mo59), [MO60](07-vehicules.md#mo60) |
| Create: Diesel Generators | [MO44](06-grande-industrie.md#mo44), [MO45](06-grande-industrie.md#mo45), [MO50](06-grande-industrie.md#mo50) |
| Create: Dragons Plus | [MO19](02-travailler-la-matiere.md#mo19) |
| Create: Dreams & Desires | [MO16](02-travailler-la-matiere.md#mo16), [MO19](02-travailler-la-matiere.md#mo19), [MO47](06-grande-industrie.md#mo47) |
| Create: Egg Production | [MO79](09-cuisine-et-vivant.md#mo79) |
| Create: Electric Trains | [MO41](05-rails-et-trains.md#mo41) |
| Create: Enchantment Industry | [MO83](10-savoir-et-metiers.md#mo83) |
| Create: Escalated | [MO21](03-deplacer-trier-commander.md#mo21), [MO34](04-lever-creuser-batir.md#mo34) |
| Create: Extra Gauges | [MO81](10-savoir-et-metiers.md#mo81), [MO84](10-savoir-et-metiers.md#mo84) |
| Create: Factory Logistics | [MO28](03-deplacer-trier-commander.md#mo28) |
| Create: FireFighting Additions | [MO54](06-grande-industrie.md#mo54) |
| Create: Forever Content Mod | [MO20](02-travailler-la-matiere.md#mo20) |
| Create: Frostworks | [MO52](06-grande-industrie.md#mo52) |
| Create: Garnished | [MO18](02-travailler-la-matiere.md#mo18), [MO75](09-cuisine-et-vivant.md#mo75) |
| Create: Geothermal | [MO47](06-grande-industrie.md#mo47) |
| Create: Harmonics | [MO86](10-savoir-et-metiers.md#mo86) |
| Create: Harmonograph | [MO85](10-savoir-et-metiers.md#mo85) |
| Create: Hydraulics | [MO32](04-lever-creuser-batir.md#mo32) |
| Create: Hypertubes | [MO23](03-deplacer-trier-commander.md#mo23) |
| Create: Integrated Farming | [MO78](09-cuisine-et-vivant.md#mo78), [MO80](09-cuisine-et-vivant.md#mo80) |
| Create: Jetpack | [MO63](07-vehicules.md#mo63) |
| Create: Let it Walk! | [MO58](07-vehicules.md#mo58) |
| Create: Liquid Fuel | [MO45](06-grande-industrie.md#mo45) |
| Create: Mechanical Extruder | [MO18](02-travailler-la-matiere.md#mo18) |
| Create: Metallurgy | [MO14](02-travailler-la-matiere.md#mo14), [MO17](02-travailler-la-matiere.md#mo17), [MO42](06-grande-industrie.md#mo42) |
| Create: Mobile Packages | [MO27](03-deplacer-trier-commander.md#mo27) |
| Create: Motorsport | [MO56](07-vehicules.md#mo56), [MO57](07-vehicules.md#mo57) |
| Create: New Age | [MO46](06-grande-industrie.md#mo46), [MO47](06-grande-industrie.md#mo47), [MO53](06-grande-industrie.md#mo53) |
| Create: Nuclear | [MO55](06-grande-industrie.md#mo55) |
| Create: Numismatics | [MO88](10-savoir-et-metiers.md#mo88) |
| Create: Parachutes | [MO67](08-espace.md#mo67) |
| Create: Power Grid | [MO53](06-grande-industrie.md#mo53) |
| Create: Power Loader | [MO02](01-mecanique.md#mo02) |
| Create: Programmable Pals | [MO85](10-savoir-et-metiers.md#mo85) |
| Create: Propulsion | [MO46](06-grande-industrie.md#mo46), [MO65](08-espace.md#mo65) |
| Create: Radars | [MO62](07-vehicules.md#mo62), [MO70](08-espace.md#mo70) |
| Create: Realism | [MO39](05-rails-et-trains.md#mo39) |
| Create: Rubberworks | [MO48](06-grande-industrie.md#mo48) |
| Create: Sandpapers | [MO16](02-travailler-la-matiere.md#mo16) |
| Create: Sensors | [MO24](03-deplacer-trier-commander.md#mo24) |
| Create: Sewers N' Systems | [MO54](06-grande-industrie.md#mo54) |
| Create: Silos | [MO22](03-deplacer-trier-commander.md#mo22) |
| Create: Simply Concrete | [MO43](06-grande-industrie.md#mo43) |
| Create: Simulated Jet Engines | [MO46](06-grande-industrie.md#mo46) |
| Create: Solarpunk | [MO47](06-grande-industrie.md#mo47), [MO50](06-grande-industrie.md#mo50) |
| Create: Solarworks | [MO47](06-grande-industrie.md#mo47) |
| Create: Sound of Steam | [MO86](10-savoir-et-metiers.md#mo86) |
| Create: Textile Works | [MO20](02-travailler-la-matiere.md#mo20) |
| Create: Towed | [MO57](07-vehicules.md#mo57) |
| Create: Track Map | [MO87](10-savoir-et-metiers.md#mo87) |
| Create: Trading Floor | [MO88](10-savoir-et-metiers.md#mo88) |
| Create: Train Parts | [MO38](05-rails-et-trains.md#mo38) |
| Create: Train Physics | [MO38](05-rails-et-trains.md#mo38) |
| Create: Vintage Improvements | [MO16](02-travailler-la-matiere.md#mo16) |
| Create: Wear & Tear | [MO10](01-mecanique.md#mo10) |
| Create:Heat | [MO47](06-grande-industrie.md#mo47) |
| create_plastics | [MO85](10-savoir-et-metiers.md#mo85) |
| Creating Space | [MO68](08-espace.md#mo68) |
| Croptopia | [MO18](02-travailler-la-matiere.md#mo18), [MO74](09-cuisine-et-vivant.md#mo74), [MO76](09-cuisine-et-vivant.md#mo76) |
| Crystallized | [MO51](06-grande-industrie.md#mo51) |
| Cuisine | [MO74](09-cuisine-et-vivant.md#mo74) |
| Dangerous Shafts | [MO10](01-mecanique.md#mo10) |
| Deep Air | [MO67](08-espace.md#mo67), [MO68](08-espace.md#mo68) |
| Diesel Generators | [MO07](01-mecanique.md#mo07) |
| Drive By Wire | [MO04](01-mecanique.md#mo04) |
| Dynamic Trees | [MO89](11-monde-dehors.md#mo89) |
| Dynamic Waters | [MO94](11-monde-dehors.md#mo94) |
| Electrical Age | [MO53](06-grande-industrie.md#mo53) |
| Electrodynamics | [MO16](02-travailler-la-matiere.md#mo16) |
| Envelope | [MO64](07-vehicules.md#mo64) |
| EnviroMine | [MO92](11-monde-dehors.md#mo92), [MO93](11-monde-dehors.md#mo93) |
| Etched | [MO82](10-savoir-et-metiers.md#mo82) |
| Eureka | [MO59](07-vehicules.md#mo59), [MO64](07-vehicules.md#mo64) |
| Exposure | [MO82](10-savoir-et-metiers.md#mo82) |
| Extended Cogwheels | [MO03](01-mecanique.md#mo03) |
| FallingTree | [MO89](11-monde-dehors.md#mo89) |
| Farm & Charm | [MO76](09-cuisine-et-vivant.md#mo76) |
| Farmer's Delight | [MO74](09-cuisine-et-vivant.md#mo74), [MO77](09-cuisine-et-vivant.md#mo77), [MO78](09-cuisine-et-vivant.md#mo78) |
| FirmaLife | [MO78](09-cuisine-et-vivant.md#mo78) |
| Flash Flood | [MO92](11-monde-dehors.md#mo92) |
| Forestry | [MO78](09-cuisine-et-vivant.md#mo78), [MO79](09-cuisine-et-vivant.md#mo79) |
| Galacticraft | [MO68](08-espace.md#mo68), [MO70](08-espace.md#mo70), [MO71](08-espace.md#mo71), [MO72](08-espace.md#mo72), [MO73](08-espace.md#mo73) |
| Gears and Tavern | [MO03](01-mecanique.md#mo03) |
| Genesis | [MO72](08-espace.md#mo72) |
| Genshin Instruments | [MO86](10-savoir-et-metiers.md#mo86) |
| Going Nuclear | [MO55](06-grande-industrie.md#mo55) |
| GregTech | [MO12](02-travailler-la-matiere.md#mo12), [MO13](02-travailler-la-matiere.md#mo13), [MO16](02-travailler-la-matiere.md#mo16), [MO42](06-grande-industrie.md#mo42), [MO44](06-grande-industrie.md#mo44), [MO46](06-grande-industrie.md#mo46), [MO48](06-grande-industrie.md#mo48), [MO49](06-grande-industrie.md#mo49), [MO51](06-grande-industrie.md#mo51), [MO52](06-grande-industrie.md#mo52) |
| Growthcraft | [MO75](09-cuisine-et-vivant.md#mo75) |
| GT New Horizons | [MO91](11-monde-dehors.md#mo91) |
| Hang Glider | [MO61](07-vehicules.md#mo61) |
| Hatchery | [MO80](09-cuisine-et-vivant.md#mo80) |
| HBM's NTM | [MO55](06-grande-industrie.md#mo55) |
| HBM's Nuclear Tech | [MO91](11-monde-dehors.md#mo91) |
| Herbal Brews | [MO76](09-cuisine-et-vivant.md#mo76) |
| Immersive Aircraft | [MO63](07-vehicules.md#mo63), [MO64](07-vehicules.md#mo64) |
| Immersive Engineering | [MO12](02-travailler-la-matiere.md#mo12), [MO13](02-travailler-la-matiere.md#mo13), [MO15](02-travailler-la-matiere.md#mo15), [MO17](02-travailler-la-matiere.md#mo17), [MO21](03-deplacer-trier-commander.md#mo21), [MO22](03-deplacer-trier-commander.md#mo22), [MO32](04-lever-creuser-batir.md#mo32), [MO42](06-grande-industrie.md#mo42), [MO43](06-grande-industrie.md#mo43), [MO46](06-grande-industrie.md#mo46), [MO50](06-grande-industrie.md#mo50), [MO53](06-grande-industrie.md#mo53) |
| Immersive Melodies | [MO86](10-savoir-et-metiers.md#mo86) |
| Immersive Paintings | [MO83](10-savoir-et-metiers.md#mo83) |
| Immersive Petroleum | [MO35](04-lever-creuser-batir.md#mo35), [MO44](06-grande-industrie.md#mo44) |
| Immersive Railroading | [MO37](05-rails-et-trains.md#mo37), [MO38](05-rails-et-trains.md#mo38), [MO41](05-rails-et-trains.md#mo41) |
| Immersive Vehicles | [MO45](06-grande-industrie.md#mo45), [MO56](07-vehicules.md#mo56), [MO57](07-vehicules.md#mo57), [MO58](07-vehicules.md#mo58), [MO59](07-vehicules.md#mo59), [MO80](09-cuisine-et-vivant.md#mo80) |
| ImmersiveThunder | [MO90](11-monde-dehors.md#mo90) |
| Integrated Dynamics | [MO24](03-deplacer-trier-commander.md#mo24) |
| Interactive | [MO09](01-mecanique.md#mo09) |
| Joy of Painting | [MO82](10-savoir-et-metiers.md#mo82) |
| Kaleidoscope Tavern | [MO75](09-cuisine-et-vivant.md#mo75) |
| Lightman's Currency | [MO88](10-savoir-et-metiers.md#mo88) |
| Litematica | [MO36](04-lever-creuser-batir.md#mo36) |
| Little Logistics | [MO21](03-deplacer-trier-commander.md#mo21), [MO40](05-rails-et-trains.md#mo40), [MO59](07-vehicules.md#mo59) |
| Loconautics | [MO38](05-rails-et-trains.md#mo38), [MO41](05-rails-et-trains.md#mo41) |
| Map Atlases | [MO87](10-savoir-et-metiers.md#mo87) |
| Meadow | [MO76](09-cuisine-et-vivant.md#mo76) |
| Measurements | [MO84](10-savoir-et-metiers.md#mo84), [MO87](10-savoir-et-metiers.md#mo87) |
| Mekanism | [MO12](02-travailler-la-matiere.md#mo12), [MO13](02-travailler-la-matiere.md#mo13), [MO46](06-grande-industrie.md#mo46), [MO49](06-grande-industrie.md#mo49), [MO52](06-grande-industrie.md#mo52), [MO55](06-grande-industrie.md#mo55) |
| Mighty Mail | [MO27](03-deplacer-trier-commander.md#mo27) |
| MineColonies | [MO35](04-lever-creuser-batir.md#mo35) |
| Minecraft Transit Railway | [MO40](05-rails-et-trains.md#mo40) |
| Molten Metals | [MO14](02-travailler-la-matiere.md#mo14) |
| Motorsport | [MO06](01-mecanique.md#mo06), [MO45](06-grande-industrie.md#mo45) |
| MrCrayfish | [MO57](07-vehicules.md#mo57) |
| MrCrayfish's Vehicle Mod | [MO56](07-vehicules.md#mo56) |
| Natural Cataclysm | [MO93](11-monde-dehors.md#mo93) |
| Net Music | [MO82](10-savoir-et-metiers.md#mo82) |
| No Tree Punching | [MO11](02-travailler-la-matiere.md#mo11) |
| Northstar | [MO65](08-espace.md#mo65), [MO67](08-espace.md#mo67), [MO71](08-espace.md#mo71), [MO73](08-espace.md#mo73) |
| Numismatic Overhaul | [MO88](10-savoir-et-metiers.md#mo88) |
| OpenComputers | [MO25](03-deplacer-trier-commander.md#mo25) |
| Orbitalis | [MO66](08-espace.md#mo66) |
| Ore Excavation | [MO12](02-travailler-la-matiere.md#mo12), [MO35](04-lever-creuser-batir.md#mo35) |
| Ornithopter Glider | [MO63](07-vehicules.md#mo63) |
| Overhauled Livestock | [MO80](09-cuisine-et-vivant.md#mo80) |
| Packing Tape | [MO27](03-deplacer-trier-commander.md#mo27) |
| Panda's Falling Trees | [MO89](11-monde-dehors.md#mo89) |
| Pantographs & Wires | [MO41](05-rails-et-trains.md#mo41) |
| Pattern Schematics | [MO36](04-lever-creuser-batir.md#mo36) |
| Petrochem | [MO44](06-grande-industrie.md#mo44), [MO48](06-grande-industrie.md#mo48), [MO49](06-grande-industrie.md#mo49) |
| Petrol's Parts | [MO05](01-mecanique.md#mo05) |
| Photomovement | [MO51](06-grande-industrie.md#mo51) |
| PneumaticCraft | [MO23](03-deplacer-trier-commander.md#mo23), [MO32](04-lever-creuser-batir.md#mo32), [MO44](06-grande-industrie.md#mo44), [MO48](06-grande-industrie.md#mo48) |
| Pollution of the Realms | [MO91](11-monde-dehors.md#mo91) |
| Powertrain | [MO06](01-mecanique.md#mo06) |
| Precise Manufacturing | [MO29](03-deplacer-trier-commander.md#mo29) |
| Productive Bees | [MO79](09-cuisine-et-vivant.md#mo79) |
| Productive Farming | [MO18](02-travailler-la-matiere.md#mo18) |
| Productive Trees | [MO78](09-cuisine-et-vivant.md#mo78) |
| Pyrotech | [MO12](02-travailler-la-matiere.md#mo12), [MO19](02-travailler-la-matiere.md#mo19) |
| Railcraft | [MO37](05-rails-et-trains.md#mo37), [MO39](05-rails-et-trains.md#mo39), [MO42](06-grande-industrie.md#mo42) |
| Railways Navigator | [MO40](05-rails-et-trains.md#mo40), [MO81](10-savoir-et-metiers.md#mo81) |
| Ratatouille | [MO17](02-travailler-la-matiere.md#mo17), [MO74](09-cuisine-et-vivant.md#mo74) |
| ReactorCraft | [MO55](06-grande-industrie.md#mo55) |
| Real Ocean Tides | [MO94](11-monde-dehors.md#mo94) |
| Refined Storage | [MO28](03-deplacer-trier-commander.md#mo28) |
| Resourceful Bees | [MO79](09-cuisine-et-vivant.md#mo79) |
| RFTools Control | [MO25](03-deplacer-trier-commander.md#mo25) |
| RocketNautics | [MO65](08-espace.md#mo65), [MO67](08-espace.md#mo67) |
| Rockhounding | [MO13](02-travailler-la-matiere.md#mo13) |
| Rockhounding Chemistry | [MO49](06-grande-industrie.md#mo49) |
| Ropeways | [MO31](04-lever-creuser-batir.md#mo31) |
| RotaryCraft | [MO07](01-mecanique.md#mo07), [MO08](01-mecanique.md#mo08), [MO16](02-travailler-la-matiere.md#mo16), [MO46](06-grande-industrie.md#mo46) |
| RS Gauges | [MO81](10-savoir-et-metiers.md#mo81), [MO84](10-savoir-et-metiers.md#mo84) |
| Sand Filter | [MO54](06-grande-industrie.md#mo54) |
| Sawit Indonesia Maju Sejahtera | [MO50](06-grande-industrie.md#mo50) |
| Scholar | [MO83](10-savoir-et-metiers.md#mo83) |
| Signals | [MO39](05-rails-et-trains.md#mo39) |
| Simple Radio | [MO62](07-vehicules.md#mo62) |
| Skydiving | [MO61](07-vehicules.md#mo61) |
| Slice & Dice | [MO77](09-cuisine-et-vivant.md#mo77) |
| Small Ships | [MO59](07-vehicules.md#mo59) |
| Sound Physics Remastered | [MO90](11-monde-dehors.md#mo90) |
| Space Reloaded | [MO73](08-espace.md#mo73) |
| SpaceCraft | [MO09](01-mecanique.md#mo09), [MO15](02-travailler-la-matiere.md#mo15), [MO25](03-deplacer-trier-commander.md#mo25), [MO27](03-deplacer-trier-commander.md#mo27), [MO30](04-lever-creuser-batir.md#mo30), [MO32](04-lever-creuser-batir.md#mo32), [MO35](04-lever-creuser-batir.md#mo35), [MO36](04-lever-creuser-batir.md#mo36), [MO45](06-grande-industrie.md#mo45), [MO52](06-grande-industrie.md#mo52), [MO53](06-grande-industrie.md#mo53), [MO55](06-grande-industrie.md#mo55), [MO56](07-vehicules.md#mo56), [MO62](07-vehicules.md#mo62), [MO63](07-vehicules.md#mo63), [MO65](08-espace.md#mo65), [MO66](08-espace.md#mo66), [MO67](08-espace.md#mo67), [MO68](08-espace.md#mo68), [MO69](08-espace.md#mo69), [MO71](08-espace.md#mo71), [MO72](08-espace.md#mo72), [MO73](08-espace.md#mo73), [MO81](10-savoir-et-metiers.md#mo81) |
| spaceguide | [MO01](01-mecanique.md#mo01) |
| Split the Atom | [MO55](06-grande-industrie.md#mo55) |
| Spyglass Astronomy | [MO87](10-savoir-et-metiers.md#mo87) |
| Starlance | [MO66](08-espace.md#mo66), [MO69](08-espace.md#mo69) |
| Steam 'n' Rails | [MO37](05-rails-et-trains.md#mo37), [MO39](05-rails-et-trains.md#mo39) |
| Stellaris | [MO71](08-espace.md#mo71), [MO73](08-espace.md#mo73) |
| Stock Market | [MO88](10-savoir-et-metiers.md#mo88) |
| Super Factory Manager | [MO24](03-deplacer-trier-commander.md#mo24) |
| Supplementaries | [MO84](10-savoir-et-metiers.md#mo84) |
| Surveyor | [MO87](10-savoir-et-metiers.md#mo87) |
| SWE Signal | [MO39](05-rails-et-trains.md#mo39) |
| TerraFirmaCraft | [MO11](02-travailler-la-matiere.md#mo11), [MO42](06-grande-industrie.md#mo42), [MO74](09-cuisine-et-vivant.md#mo74), [MO92](11-monde-dehors.md#mo92) |
| TFMG | [MO15](02-travailler-la-matiere.md#mo15), [MO53](06-grande-industrie.md#mo53) |
| The Factory Must Grow | [MO14](02-travailler-la-matiere.md#mo14), [MO42](06-grande-industrie.md#mo42), [MO43](06-grande-industrie.md#mo43), [MO44](06-grande-industrie.md#mo44), [MO45](06-grande-industrie.md#mo45), [MO48](06-grande-industrie.md#mo48), [MO49](06-grande-industrie.md#mo49) |
| The Trembling Earth | [MO93](11-monde-dehors.md#mo93) |
| Tinkers' Construct | [MO14](02-travailler-la-matiere.md#mo14) |
| TIS-3D | [MO25](03-deplacer-trier-commander.md#mo25) |
| Track Map | [MO40](05-rails-et-trains.md#mo40) |
| Trackwork | [MO30](04-lever-creuser-batir.md#mo30), [MO56](07-vehicules.md#mo56), [MO58](07-vehicules.md#mo58) |
| Tradeworks | [MO14](02-travailler-la-matiere.md#mo14) |
| Traincraft | [MO37](05-rails-et-trains.md#mo37) |
| Trainutilities | [MO38](05-rails-et-trains.md#mo38) |
| Tramways | [MO41](05-rails-et-trains.md#mo41) |
| Transmission | [MO03](01-mecanique.md#mo03) |
| TreeChop | [MO89](11-monde-dehors.md#mo89) |
| Ultimate Car | [MO50](06-grande-industrie.md#mo50), [MO57](07-vehicules.md#mo57) |
| Unseaworthy | [MO61](07-vehicules.md#mo61) |
| Valkyrien Sails | [MO31](04-lever-creuser-batir.md#mo31), [MO59](07-vehicules.md#mo59) |
| Valkyrien Skies | [MO09](01-mecanique.md#mo09), [MO30](04-lever-creuser-batir.md#mo30), [MO58](07-vehicules.md#mo58) |
| Vinery | [MO75](09-cuisine-et-vivant.md#mo75) |
| Vintage Improvements | [MO15](02-travailler-la-matiere.md#mo15) |
| VSIE | [MO69](08-espace.md#mo69) |
| Water Erosion | [MO92](11-monde-dehors.md#mo92) |
| XercaMusic | [MO86](10-savoir-et-metiers.md#mo86) |
| Ziplines | [MO31](04-lever-creuser-batir.md#mo31) |

Les audits en citent bien davantage, avec leur licence et ce que chacun fait.

## Ce que nous n'avons pas lu

- **Les mods à code fermé.** On n'en connaît que la page. Chaque audit les nomme.
- **La famille « outils, sciences, arts et société ».** L'agent qui devait l'étudier a été arrêté par les protections de l'outil, avant
  d'avoir rien écrit. Nous ne l'avons pas refait. L'étape 10 du plan vient donc du recensement, des blocs de Create et de nos propres
  besoins, pas d'une lecture du code de ces mods.
- **Ce qui n'est que sur d'autres sites** : GitHub seul, Planet Minecraft, forums.
