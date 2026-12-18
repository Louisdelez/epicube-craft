package epicube

// Numéros des fonctions du jeu. Ils sont les mêmes pour le kit Rust (modkit/src/lib.rs, module op) : le jeu et
// les kits doivent s'accorder sur cette liste.
const (
	// Côté serveur (mods et plugins).
	OpLog       uint32 = 1
	OpListen    uint32 = 2
	OpCommand   uint32 = 3
	OpBlock     uint32 = 4
	OpStoreGet  uint32 = 5
	OpStoreSet  uint32 = 6
	OpSay       uint32 = 7
	OpTell      uint32 = 8
	OpPlayers   uint32 = 9
	OpOnline    uint32 = 10
	OpPos       uint32 = 11
	OpTeleport  uint32 = 12
	OpGive      uint32 = 13
	OpHealth    uint32 = 14
	OpSetHealth uint32 = 15
	OpMode      uint32 = 16
	OpKick      uint32 = 17
	OpSend      uint32 = 18
	OpGetBlock  uint32 = 19
	OpSetBlock  uint32 = 20
	OpTime      uint32 = 21
	OpSetTime   uint32 = 22
	OpItem      uint32 = 23
	OpRecipe    uint32 = 24
	OpSmelt     uint32 = 25
	OpOre       uint32 = 26
	OpCount     uint32 = 27
	OpTake      uint32 = 28
	OpHeld      uint32 = 29
	OpSetMode   uint32 = 30
	OpHunger    uint32 = 31
	OpSetHunger uint32 = 32
	OpSpawn     uint32 = 33
	OpDrop      uint32 = 34
	OpExplode   uint32 = 35
	OpDimension uint32 = 36
	OpMob       uint32 = 37
	OpSound     uint32 = 38
	OpRule      uint32 = 39
	OpDamage    uint32 = 40
	OpSetHome   uint32 = 41
	OpClear     uint32 = 42
	OpTop       uint32 = 43
	OpFill      uint32 = 44
	OpInfo      uint32 = 45
	OpChest     uint32 = 46
	OpEnchant   uint32 = 47
	OpTakeHeld  uint32 = 48
	OpGiveStack uint32 = 49
	OpEmit      uint32 = 50
	OpIsOp      uint32 = 51
	OpConfig    uint32 = 52
	OpLoaded    uint32 = 53

	// Des deux côtés.
	OpSide uint32 = 90
	OpFail uint32 = 91

	// Côté écran (mods et extensions).
	OpCLog       uint32 = 100
	OpCSend      uint32 = 102
	OpCChat      uint32 = 103
	OpCPos       uint32 = 104
	OpCText      uint32 = 105
	OpCRect      uint32 = 106
	OpCScreen    uint32 = 107
	OpCTextWidth uint32 = 108
	OpCOpen      uint32 = 109
	OpCClose     uint32 = 110
	OpCMouse     uint32 = 111
	OpCImage     uint32 = 112
	OpCIcon      uint32 = 113
	OpCSound     uint32 = 114
	OpCQuad      uint32 = 115
	OpCGrid      uint32 = 116

	// Extensions seulement : ce que voit le joueur.
	OpEFps       uint32 = 500
	OpEPing      uint32 = 501
	OpETime      uint32 = 502
	OpEDimension uint32 = 503
	OpEHealth    uint32 = 504
	OpEFood      uint32 = 505
	OpELook      uint32 = 506
	OpEHeld      uint32 = 507
	OpEArmor     uint32 = 508
	OpEMode      uint32 = 509
	OpESetting   uint32 = 510
	OpEMap       uint32 = 511
	OpENearby    uint32 = 512
	OpECave      uint32 = 513
	OpENight     uint32 = 514
	OpEReserve   uint32 = 515
	OpEDebug     uint32 = 516
	OpECount     uint32 = 517
	OpEOffhand   uint32 = 518
	OpEPlayerPos uint32 = 519
	// Vague 1 du plan des extensions : l'état du joueur, la visée, les entités, les blocs, le HUD du jeu.
	OpEXp          uint32 = 520
	OpEAir         uint32 = 521
	OpEArmorPoints uint32 = 522
	OpEAbsorption  uint32 = 523
	OpEEffects     uint32 = 524
	OpECooldown    uint32 = 525
	OpEUsing       uint32 = 526
	OpESlot        uint32 = 527
	OpESelected    uint32 = 528
	OpEMotion      uint32 = 529
	OpEState       uint32 = 530
	OpEMount       uint32 = 531
	OpEBiome       uint32 = 532
	OpELight       uint32 = 533
	OpEPlayers     uint32 = 534
	OpETarget      uint32 = 535
	OpEEntities    uint32 = 536
	OpEBlock       uint32 = 537
	OpEHide        uint32 = 538
	OpELayout      uint32 = 539
	// Vague 2 : la fiche d'un objet, les écrans du jeu et leurs info-bulles, le contenu du jeu.
	OpEItem     uint32 = 540
	OpEDig      uint32 = 541
	OpEHover    uint32 = 542
	OpEWindow   uint32 = 543
	OpETip      uint32 = 544
	OpERecipes  uint32 = 545
	OpEItems    uint32 = 546
	OpETrades   uint32 = 547
	OpEExploits uint32 = 548
	OpEMissing  uint32 = 549
	OpEStats    uint32 = 550
	OpEAsk      uint32 = 551
	OpESatiety  uint32 = 552
	OpEButtons  uint32 = 553
	OpETabs     uint32 = 554
	OpESlots    uint32 = 555
	OpEAbove    uint32 = 556
)
