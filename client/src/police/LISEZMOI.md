# Police japonaise : Misaki Gothic (美咲ゴシック)

`misaki_gothic.bin` est tiré de la police à points 8 × 8 « 美咲フォント » (version du 2021-05-05),
Copyright (C) 2002-2021 Num Kadoma — https://littlelimit.net/misaki.htm

Licence de la police, telle qu'elle est donnée dans son archive :

> These fonts are free softwares.
> Unlimited permission is granted to use, copy, and distribute it, with or without modification, either
> commercially and noncommercially.
> THESE FONTS ARE PROVIDED "AS IS" WITHOUT WARRANTY.

Format : un enregistrement de 11 octets par caractère, triés par code — le code Unicode (u16, petit-boutiste),
l'avance en points (8 pleine chasse, 4 demi-chasse), puis les 8 rangées du dessin de haut en bas (bit 7 = colonne de
gauche). Les rangées 0 à 6 correspondent aux rangées des capitales de la police du jeu ; la rangée 7 à celle des
jambages. L'ASCII y est aussi, en demi-chasse : il ne sert qu'avec l'option « Police Unicode forcée » ; sinon l'ASCII et les
lettres accentuées gardent la police dessinée pour le jeu.

# Police de l'interface : Inter

`inter.ttf` est la police Inter, Copyright (c) 2016 The Inter Project Authors (https://github.com/rsms/inter), sous licence
SIL Open Font License 1.1 : le texte entier est dans `inter-OFL.txt`. Elle peut être embarquée dans un jeu vendu ; elle ne peut pas
être vendue seule.
