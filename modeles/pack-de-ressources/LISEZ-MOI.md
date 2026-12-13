# Modèle de pack de ressources

Un pack change l'apparence et les sons du jeu, sans programme : on remplace des images et des sons.

```
pack-de-ressources/
├── pack.json                 le nom, la version, l'auteur
├── textures/
│   ├── blocs/<nom>.png       une texture de bloc par fichier (dirt.png, grass_top.png...)
│   └── objets/<nom>.png      une icône d'objet (pomme.png, ou le nom de sa tuile)
└── sons/
    ├── sfx/<nom>.ogg         un bruitage (clic.wav remplace tous les « clic »)
    ├── ambiance/<nom>.ogg    une ambiance en boucle
    └── musique/<nom>.ogg     une musique
```

- Les images sont carrées : 8, 16, 32, 64 ou 128 pixels de côté. En dessous de 64, chaque pixel est agrandi tel
  quel (net, sans flou) ; en 128, la texture s'affiche à pleine finesse quand le jeu est réglé sur 128 x 128.
- Le nom d'une texture est celui de sa tuile (la liste complète est dans docs/ressources.md). Le plus simple :
  Paramètres > Packs de ressources > Créer un pack écrit toutes les textures des blocs du jeu, déjà nommées.
- Un son remplace toutes les variantes du jeu du même nom (`pas_herbe.ogg` remplace `pas_herbe_1`, `_2`...).
  Formats : .ogg, .wav, .mp3, .flac.

Pour l'essayer : copiez ce dossier (ou un .zip de son contenu) dans le dossier `packs` du jeu, puis allumez-le dans
Paramètres > Packs de ressources.
