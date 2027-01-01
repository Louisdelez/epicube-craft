//! Ce que disent les gens d'Amerique, en trois langues (lots H12 a H17). Le serveur parle francais ; le client reconnait la
//! phrase et la redit dans la langue du joueur. « {} » : un nom ou un nombre, lui-meme traduit s'il est connu.

/// Une phrase : en francais, en anglais, en japonais.
pub type Dit = [&'static str; 3];

pub static DITS: &[Dit] = &[
    // La vie des villages (H13).
    ["Aucune réunion ne se tient ici en ce moment.", "No town meeting is being held here right now.", "今ここで集会は開かれていません。"],
    ["Votez 1, 2 ou 3.", "Vote 1, 2 or 3.", "1、2、3のどれかに投票してください。"],
    ["Vous votez pour {}.", "You vote for {}.", "{}に投票しました。"],
    ["La cloche sonne la réunion du village : que bâtir ensuite ? Cliquez pour voter.", "The bell calls a town meeting: what should we build next? Click to vote.", "集会の鐘が鳴りました。次に何を建てましょう？クリックして投票。"],
    ["[ {} ]", "[ {} ]", "[ {} ]"],
    ["Le village a voté {}, mais il ne reste plus de terrain plat.", "The town voted for {}, but there is no flat ground left.", "町は{}に決めましたが、平らな土地がもうありません。"],
    ["Le village a voté {}. Le chantier s'ouvre {} : apportez un bloc, il servira.", "The town voted for {}. Work begins {}: bring a block, it will help.", "町は{}に決めました。{}で工事が始まります。ブロックを持って来れば役に立ちます。"],
    ["C'est fini : le village a bâti {} ensemble. Merci à tous !", "It is done: the town built {} together. Thank you all!", "完成です！町のみんなで{}を建てました。ありがとう！"],
    ["Chantier : {} %", "Building: {}%", "工事：{}%"],
    ["une grange", "a barn", "納屋"],
    ["un kiosque à musique", "a bandstand", "音楽堂"],
    ["une maison", "a house", "家"],
    ["une éolienne", "a windmill", "風車"],
    ["un château d'eau", "a water tower", "給水塔"],
    ["à l'est", "to the east", "東"],
    ["à l'ouest", "to the west", "西"],
    ["au sud", "to the south", "南"],
    ["au nord", "to the north", "北"],
    // Le cirque (H12).
    ["Le cirque est en ville pour trois jours ! Cherchez le chapiteau rouge et blanc.", "The circus is in town for three days! Look for the red and white big top.", "サーカスが三日間やって来ました！赤と白のテントを探してください。"],
    ["Le cirque a plié sa toile : il repart vers une autre ville.", "The circus has folded its tent and left for another town.", "サーカスはテントをたたみ、次の町へ向かいました。"],
    // Les fetes (H14).
    ["C'est jour de fête : {} ! Tout le monde se retrouve sur la place dès l'après-midi.", "Today is a feast day: {}! Everyone meets on the square from the afternoon on.", "今日はお祭り：{}！午後からみんなが広場に集まります。"],
    ["Mardi gras", "Mardi Gras", "マルディグラ"],
    ["Foire du comté", "County Fair", "カウンティフェア"],
    ["Juneteenth", "Juneteenth", "ジューンティーンス"],
    ["4 Juillet", "Fourth of July", "独立記念日"],
    ["Fête des moissons", "Harvest Festival", "収穫祭"],
    ["Halloween", "Halloween", "ハロウィン"],
    ["Thanksgiving", "Thanksgiving", "感謝祭"],
    ["Noël", "Christmas", "クリスマス"],
    ["Le défilé passe ! Des colliers pleuvent des balcons : attrapez-les.", "Here comes the parade! Beads rain from the balconies: catch them.", "パレードです！バルコニーから首飾りが降ってきます。つかまえて！"],
    ["Trois concours à la coupe : la plus grosse courge, la meilleure tarte, la plus belle vache.", "Three contests at the cup: biggest squash, best pie, finest cow.", "カップの前で三つの競技：一番大きなカボチャ、一番おいしいパイ、一番立派な牛。"],
    ["On fête la liberté, dite au Texas le 19 juin 1865. La table est mise pour tous.", "We celebrate freedom, announced in Texas on June 19, 1865. The table is set for all.", "1865年6月19日、テキサスに告げられた自由を祝います。食卓はみんなのためにあります。"],
    ["Fanfare et barbecue ; à la tombée du soir, levez les yeux.", "Brass band and barbecue; at nightfall, look up.", "音楽隊とバーベキュー。日が暮れたら空を見上げてください。"],
    ["Maïs, haricot et courge ont poussé ensemble. Ce soir, on danse.", "Corn, beans and squash grew together. Tonight, we dance.", "トウモロコシと豆とカボチャが一緒に育ちました。今夜は踊りましょう。"],
    ["Frappez aux portes : les habitants ont des bonbons. Gare aux monstres, ils se déguisent aussi.", "Knock on doors: people have candy. Beware of monsters, they dress up too.", "家を訪ねればお菓子がもらえます。怪物も仮装しているので気をつけて。"],
    ["La table est longue : asseyez-vous et partagez la dinde.", "The table is long: sit down and share the turkey.", "長い食卓です。座って七面鳥を分け合いましょう。"],
    ["Joyeux Noël ! Un paquet vous attend sous le sapin.", "Merry Christmas! A parcel is waiting for you under the tree.", "メリークリスマス！木の下に贈り物があります。"],
    ["Un voisin wampanoag vous dit : « Pour beaucoup des miens, ce jour est un jour de deuil. Nous étions là avant ce repas, et nous sommes encore là. »", "A Wampanoag neighbor tells you: “For many of my people, this is a day of mourning. We were here before that meal, and we are still here.”", "ワンパノアグの隣人が言います。「私たちの多くにとって、今日は悲しみの日です。あの食事の前から私たちはここにいて、今もここにいます。」"],
    ["« Des bonbons ou un sort ! »", "“Trick or treat!”", "「お菓子をくれなきゃいたずらするぞ！」"],
    ["La coupe attend la prochaine foire du comté.", "The cup is waiting for the next county fair.", "カップは次のカウンティフェアを待っています。"],
    ["Présentez une courge, une tarte, ou une vache en longe.", "Show a squash, a pie, or a cow on a lead.", "カボチャかパイ、または綱でつないだ牛を見せてください。"],
    ["Vous avez déjà concouru : un essai par foire.", "You have already entered: one try per fair.", "もう参加しました。一回のフェアに一度だけです。"],
    ["{} gagne le concours : {} !", "{} wins the contest: {}!", "{}が優勝：{}！"],
    ["{} obtient une belle deuxième place : {}.", "{} takes a fine second place: {}.", "{}はみごと二位：{}。"],
    ["la plus grosse courge", "the biggest squash", "一番大きなカボチャ"],
    ["la meilleure tarte", "the best pie", "一番おいしいパイ"],
    ["la plus belle vache", "the finest cow", "一番立派な牛"],
    ["{} kg : la plus belle prise de la foire !", "{} kg: the best catch of the fair!", "{}kg：フェアで一番の大物！"],
    ["{} kg", "{} kg", "{}kg"],
    ["{} gagne le concours de pêche de la foire !", "{} wins the fair's fishing contest!", "{}がフェアの釣り大会で優勝！"],
    // Les jeux (H15).
    ["{} joue avec les Bleus.", "{} joins the Blues.", "{}は青チームに入りました。"],
    ["{} joue avec les Rouges.", "{} joins the Reds.", "{}は赤チームに入りました。"],
    ["Posez quatre bases en losange, à six blocs ou plus l'une de l'autre.", "Set four bases in a diamond, six blocks or more apart.", "四つのベースを六ブロック以上はなして、ひし形に置いてください。"],
    ["Baseball ! Vous jouez avec les Bleus. La partie commence dans trente secondes ; un autre joueur peut toucher le marbre pour mener les Rouges.", "Baseball! You play for the Blues. The game starts in thirty seconds; another player can touch home plate to lead the Reds.", "野球です！あなたは青チーム。三十秒後に始まります。他の人も本塁にさわれば赤チームで参加できます。"],
    ["Au jeu ! Les Bleus frappent les premiers. Au bâton : regardez la balle, et frappez quand elle arrive.", "Play ball! The Blues bat first. At bat: watch the ball and swing when it comes.", "プレイボール！先攻は青チーム。ボールをよく見て、来たら打ってください。"],
    ["{} est au bâton : au marbre, batte en main.", "{} is at bat: to home plate, bat in hand.", "{}の打席です。バットを持って本塁へ。"],
    ["Première base !", "First base!", "一塁！"],
    ["Deuxième base !", "Second base!", "二塁！"],
    ["Troisième base !", "Third base!", "三塁！"],
    ["Au marbre !", "Home!", "ホームイン！"],
    ["Trois prises : le frappeur est retiré.", "Three strikes: the batter is out.", "三振、アウト。"],
    ["Fausse balle ! {} prise", "Foul ball! Strike {}", "ファウル！ストライク{}"],
    ["{} prise", "Strike {}", "ストライク{}"],
    ["{} rattrape la balle : retiré !", "{} catches the ball: out!", "{}がボールを取りました。アウト！"],
    ["La balle est prise au vol : retiré !", "The ball is caught: out!", "ボールを取られました。アウト！"],
    ["Coup de circuit !", "Home run!", "ホームラン！"],
    ["Bon coup ! Courez toucher les bases.", "Good hit! Run and touch the bases.", "ヒット！走ってベースをふんでください。"],
    ["{} point(s) ! Bleus {}, Rouges {}", "{} run(s)! Blues {}, Reds {}", "{}点！青{}、赤{}"],
    ["Manche {} : aux Bleus de frapper. Bleus {}, Rouges {}", "Inning {}: Blues at bat. Blues {}, Reds {}", "{}回、青の攻撃。青{}、赤{}"],
    ["Manche {} : aux Rouges de frapper. Bleus {}, Rouges {}", "Inning {}: Reds at bat. Blues {}, Reds {}", "{}回、赤の攻撃。青{}、赤{}"],
    ["Fin de la partie : les Bleus gagnent, {} à {} !", "Game over: the Blues win, {} to {}!", "試合終了。{}対{}で青の勝ち！"],
    ["Fin de la partie : les Rouges gagnent, {} à {} !", "Game over: the Reds win, {} to {}!", "試合終了。{}対{}で赤の勝ち！"],
    ["Fin de la partie : égalité, {} à {}.", "Game over: a tie, {} to {}.", "試合終了。{}対{}で引き分け。"],
    ["{} gagne aux fers à cheval : 21 points !", "{} wins at horseshoes: 21 points!", "{}がてい鉄投げで勝ち：21点！"],
    ["Au piquet ! {} points sur 21", "Ringer! {} points out of 21", "命中！21点中{}点"],
    ["Tout près : {} points sur 21", "Close: {} points out of 21", "おしい：21点中{}点"],
    ["Dompté !", "Tamed!", "手なずけた！"],
    ["Rodéo : {} secondes, votre record !", "Rodeo: {} seconds, your best!", "ロデオ：{}秒、自己最高！"],
    ["Rodéo : {} secondes", "Rodeo: {} seconds", "ロデオ：{}秒"],
    ["{} boucle le tour des bases à cheval en {} secondes.", "{} rides around the bases in {} seconds.", "{}は馬でベースを{}秒で一周しました。"],
    ["Course ! Faites le tour des trois autres bases et revenez.", "Race! Ride around the three other bases and come back.", "競走！残りの三つのベースを回ってもどってください。"],
    // Les quetes et les conteurs (H16).
    ["Défi « {} » : {}.", "Challenge “{}”: {}.", "挑戦「{}」：{}。"],
    ["[ Relever le défi ]", "[ Take the challenge ]", "[ 挑戦する ]"],
    ["Quête commencée : {} ({}).", "Quest started: {} ({}).", "クエスト開始：{}（{}）。"],
    ["Cette quête n'existe pas.", "There is no such quest.", "そのクエストはありません。"],
    ["Vous avez déjà fini cette quête.", "You have already finished this quest.", "そのクエストはもう終わりました。"],
    ["{} : fini", "{}: done", "{}：完了"],
    ["{} : {}", "{}: {}", "{}：{}"],
    ["{} : {} sur {}", "{}: {} of {}", "{}：{}／{}"],
    ["Aucune quête en cours. Le soir, écoutez les conteurs autour du feu.", "No quest yet. In the evening, listen to the storytellers by the fire.", "クエストはありません。夜、火のそばで語り手の話を聞いてください。"],
    ["Quête finie : {} !", "Quest finished: {}!", "クエスト完了：{}！"],
    ["La machine a gagné cette fois. Revenez écouter le conteur pour la défier encore.", "The machine won this time. Come back to the storyteller to challenge it again.", "今回は機械の勝ちです。もう一度挑むなら語り手のところへ。"],
    ["Contre la machine", "Against the Machine", "機械との勝負"],
    ["Le bûcheron géant", "The Giant Lumberjack", "大きな木こり"],
    ["Des pommiers partout", "Apple Trees Everywhere", "どこにでもリンゴの木"],
    ["Plus têtu qu'un mustang", "Stubborn as a Mustang", "野生馬より頑固"],
    ["Deux arbres", "Two Trees", "二本の木"],
    ["Le cadeau", "The Gift", "贈り物"],
    ["percez 120 blocs de roche en cinq minutes", "drill through 120 blocks of rock in five minutes", "五分で岩を120ブロック掘る"],
    ["abattez 64 troncs de séquoia, de douglas ou de pin", "fell 64 logs of sequoia, Douglas fir or pine", "セコイアかベイマツか松の丸太を64本切る"],
    ["plantez 10 pousses de pommier", "plant 10 apple saplings", "リンゴの苗を10本植える"],
    ["domptez 2 montures sauvages", "tame 2 wild mounts", "野生の馬を2頭手なずける"],
    ["plantez un cornouiller au Japon et un cerisier en Amérique", "plant a dogwood in Japan and a cherry tree in America", "日本にハナミズキを、アメリカに桜を植える"],
    ["portez le plan du télégraphe à un forgeron du Japon", "take the telegraph plans to a smith in Japan", "電信機の図面を日本の鍛冶屋に届ける"],
    ["Un cornouiller d'Amérique pousse au Japon, comme en 1915.", "An American dogwood grows in Japan, as in 1915.", "1915年のように、日本にアメリカのハナミズキが育ちます。"],
    ["Un cerisier du Japon pousse en Amérique, comme en 1912.", "A Japanese cherry tree grows in America, as in 1912.", "1912年のように、アメリカに日本の桜が育ちます。"],
    ["Les deux arbres sont en terre. Allez le dire à Manzō, au port baleinier.", "Both trees are in the ground. Go and tell Manzō, at the whaling port.", "二本の木を植えました。捕鯨の港のマンゾウに伝えましょう。"],
    ["Manzō : « J'avais quatorze ans quand la tempête m'a pris. Un baleinier d'ici m'a ramassé sur un rocher. J'ai deux pays, maintenant. »", "Manzō: “I was fourteen when the storm took me. A whaler from here picked me up off a rock. I have two countries now.”", "マンゾウ「十四のとき嵐にあいました。岩の上の私を、ここの捕鯨船が拾ってくれた。今は国が二つあります。」"],
    ["Manzō : « Plante ce cornouiller au Japon. Rapporte un cerisier, et plante-le ici. Un arbre, ça parle toutes les langues. »", "Manzō: “Plant this dogwood in Japan. Bring back a cherry tree and plant it here. A tree speaks every language.”", "マンゾウ「このハナミズキを日本に植えておくれ。桜を持ち帰って、ここに植えるんだ。木はどの国の言葉も話す。」"],
    ["Manzō : « Les deux ont pris ? Alors ils fleuriront la même semaine, et quelqu'un, là-bas, pensera à ici. Merci. »", "Manzō: “Both took root? Then they will bloom the same week, and someone over there will think of here. Thank you.”", "マンゾウ「両方とも根づいたか。なら同じ週に咲いて、向こうの誰かがここを思うだろう。ありがとう。」"],
    ["Manzō : « Un cornouiller là-bas, un cerisier ici. Prends ton temps : les arbres prennent le leur. »", "Manzō: “A dogwood there, a cherry tree here. Take your time: trees take theirs.”", "マンゾウ「向こうにハナミズキ、ここに桜。急がなくていい。木も急がない。」"],
    ["Manzō : « Tu as vu nos fils sur les poteaux ? Une phrase y court plus vite qu'un cheval. Porte ce plan à un forgeron du Japon : c'est un cadeau. »", "Manzō: “Have you seen our wires on the poles? A sentence runs there faster than a horse. Take these plans to a smith in Japan: it is a gift.”", "マンゾウ「柱の上の線を見たか。言葉が馬より速く走る。この図面を日本の鍛冶屋に届けておくれ。贈り物だ。」"],
    ["Manzō : « Le plan, un forgeron, le Japon. Tu ne l'as pas perdu, au moins ? »", "Manzō: “The plans, a smith, Japan. You have not lost them, have you?”", "マンゾウ「図面を、鍛冶屋に、日本で。なくしてはいないだろうね。」"],
    ["Le forgeron déroule le plan, longtemps. « Un fil, et la voix passe la montagne… Dites-leur que nous l'essaierons demain. »", "The smith unrolls the plans and looks for a long time. “One wire, and the voice crosses the mountain… Tell them we will try it tomorrow.”", "鍛冶屋は長いこと図面を見つめました。「線一本で声が山をこえる…明日ためすと伝えてください。」"],
    // John Henry.
    ["« John Henry était né un marteau à la main. C'est ce que disait sa mère, et elle avait mal aux bras rien que d'en parler. »", "“John Henry was born with a hammer in his hand. So said his mother, and her arms ached just telling it.”", "「ジョン・ヘンリーはハンマーを持って生まれた。母親がそう言って、話すだけで腕が痛いとさ。」"],
    ["« Un homme noir, libre, le plus fort du chemin de fer. Quand il frappait, on remettait sa montre à l'heure trois vallées plus loin. »", "“A free Black man, the strongest on the railroad. When he struck, folks three valleys away set their watches by it.”", "「自由な黒人で、鉄道一の力持ち。彼が打つ音で、三つ向こうの谷の人が時計を合わせた。」"],
    ["« Un jour, la compagnie apporte une foreuse à vapeur. Le contremaître dit : plus besoin d'hommes. John Henry dit : on verra. »", "“One day the company brings a steam drill. The boss says: no more need for men. John Henry says: we'll see.”", "「ある日、会社が蒸気の掘削機を運んできた。親方は言う、もう人は要らん。ヘンリーは言う、見てみよう。」"],
    ["« Du lever au coucher, la machine d'un côté, lui de l'autre. La montagne en a perdu une dent. »", "“Sunup to sundown, the machine on one side, him on the other. The mountain lost a tooth over it.”", "「日の出から日没まで、機械と人の勝負。山の歯が一本欠けたよ。」"],
    ["« Il a gagné. Et il s'est couché là, le marteau contre lui, fatigué pour toujours. Les trains passent encore dans son tunnel. »", "“He won. And he lay down there, hammer at his side, tired forever. Trains still run through his tunnel.”", "「彼は勝った。そしてハンマーを抱いて横になり、永遠に眠った。列車は今も彼のトンネルを通る。」"],
    ["« Et toi ? La machine perce cent vingt blocs en cinq minutes. Tu fais mieux ? »", "“And you? The machine drills a hundred and twenty blocks in five minutes. Can you beat that?”", "「お前はどうだ。機械は五分で百二十ブロック掘るぞ。勝てるか？」"],
    // Paul Bunyan.
    ["« Paul Bunyan ? Il a fallu cinq cigognes pour le livrer. Il se peignait la barbe avec un pin. »", "“Paul Bunyan? It took five storks to deliver him. He combed his beard with a pine tree.”", "「ポール・バニヤンか。運ぶのにコウノトリが五羽かかった。ひげは松の木でとかしたとさ。」"],
    ["« Son bœuf Babe était bleu, parce que cet hiver-là, la neige aussi était bleue. Ses pas ont fait les dix mille lacs. »", "“His ox Babe was blue, because that winter the snow was blue too. His footsteps made the ten thousand lakes.”", "「牛のベイブは青かった。その冬は雪まで青かったからな。足あとが一万の湖になった。」"],
    ["« Le matin, il faisait ses crêpes sur une poêle si grande qu'on la graissait en patins, un jambon sous chaque pied. »", "“Mornings he made pancakes on a griddle so big they greased it by skating, a ham strapped to each foot.”", "「朝のパンケーキを焼く鉄板は大きくて、足にハムをつけてすべりながら油をひいた。」"],
    ["« Il a coupé le Dakota en une semaine. Le lundi, il avait un peu mal à la tête. »", "“He logged off Dakota in one week. On Monday he had a bit of a headache.”", "「ダコタの木を一週間で切った。月曜は少し頭が痛かったそうだ。」"],
    ["« Il fait moins froid depuis, mais les arbres ont gardé la peur : écoutez-les craquer. »", "“It is not so cold since, but the trees are still scared: hear them creak.”", "「それから寒さはゆるんだが、木はまだこわがっている。きしむ音を聞いてごらん。」"],
    ["« Soixante-quatre troncs de géants, et je dirai ton nom après le sien. »", "“Sixty-four logs from the giants, and I will say your name after his.”", "「大木の丸太を六十四本。そうしたらお前の名を彼の次に語ろう。」"],
    // Johnny Appleseed.
    ["« Johnny Appleseed marchait pieds nus, une casserole sur la tête, un sac de pépins sur l'épaule. »", "“Johnny Appleseed walked barefoot, a pot on his head, a sack of seeds on his shoulder.”", "「ジョニー・アップルシードははだしで歩いた。頭になべ、肩に種の袋。」"],
    ["« Celui-là a vraiment vécu : il s'appelait John Chapman, il venait du Massachusetts. »", "“That one really lived: his name was John Chapman, from Massachusetts.”", "「この人は本当にいた。ジョン・チャップマン、マサチューセッツの生まれだ。」"],
    ["« Il plantait, il faisait une barrière, il repartait. Dix ans après, quelqu'un ouvrait sa porte sur un verger. »", "“He planted, put up a fence, moved on. Ten years later, someone opened their door onto an orchard.”", "「植えて、さくを作って、また歩く。十年後、誰かが戸を開けるとそこはリンゴ園だ。」"],
    ["« On dit qu'il a éteint son feu une nuit, parce que les moustiques s'y brûlaient. »", "“They say he put out his fire one night, because mosquitoes were burning in it.”", "「ある夜、蚊が焼けるのがかわいそうで、火を消したそうだ。」"],
    ["« Ses pommes étaient aigres comme tout. On en faisait du cidre, et personne ne s'en est plaint. »", "“His apples were sour as can be. Folks made cider with them, and nobody complained.”", "「彼のリンゴはとてもすっぱい。酒にしたら、誰も文句を言わなかった。」"],
    ["« Dix pommiers. Pas pour toi : pour celui qui passera. »", "“Ten apple trees. Not for you: for whoever comes by.”", "「リンゴの木を十本。自分のためじゃない、次に通る人のためだ。」"],
    // Pecos Bill.
    ["« Pecos Bill est tombé du chariot à un an. Les coyotes l'ont élevé. Il a cru longtemps qu'il en était un. »", "“Pecos Bill fell off the wagon at one. Coyotes raised him. For years he thought he was one.”", "「ペコス・ビルは一才で馬車から落ち、コヨーテに育てられた。長いこと自分もコヨーテだと思っていた。」"],
    ["« Son fouet était un serpent à sonnette. Vivant, oui. Ils s'entendaient bien. »", "“His whip was a rattlesnake. Alive, yes. They got along fine.”", "「むちはガラガラヘビだった。生きていたよ。仲は良かった。」"],
    ["« Une année de sécheresse, il a pris une tornade au lasso et l'a chevauchée jusqu'à ce qu'elle pleure. »", "“One year of drought, he roped a tornado and rode it until it cried.”", "「日照りの年、竜巻を投げなわでとらえ、泣き出すまで乗り回した。」"],
    ["« Ça a fait le golfe de Californie. Enfin, c'est ce qu'il a dit, et qui allait le contredire ? »", "“That made the Gulf of California. Well, so he said, and who was going to argue?”", "「その涙がカリフォルニア湾になった。本人がそう言うんだ、誰が反対できる？」"],
    ["« Son cheval s'appelait Faiseur-de-veuves. Personne d'autre n'est resté dessus assez longtemps pour le raconter. »", "“His horse was called Widow-Maker. Nobody else stayed on long enough to tell about it.”", "「馬の名は後家作り。他に乗っていられた者はいない。」"],
    ["« Deux montures sauvages, à toi tout seul, et je te compte parmi les siens. »", "“Two wild mounts, all by yourself, and I will count you among his own.”", "「一人で野生の馬を二頭。できたら仲間と認めよう。」"],
    // Le carnet (H17).
    ["Votre carnet de route prend ses premières notes. Ouvrez un carnet, ou tapez /carnet.", "Your travel journal has its first notes. Open a journal, or type /carnet.", "旅の手帳に最初の記録がつきました。手帳を開くか /carnet と入力してください。"],
    // Les legendes et les donjons (etape 6).
    ["  Paire n° {}", "  Pair No. {}", "  対の番号：{}"],
    ["  Repas restants : {}", "  Meals left: {}", "  残りの食事：{}"],
    ["« Son marteau ? Il est resté dans le tunnel, avec la machine. On dit qu'elle tourne encore, dans les montagnes de l'est. »", "“His hammer? It stayed in the tunnel, with the machine. They say it still runs, in the eastern mountains.”", "「あの人のハンマーか？ 機械といっしょにトンネルに残った。東の山で、まだ動いているそうだ。」"],
    ["Une petite voix, dans l'herbe : « {} »", "A small voice, in the grass: “{}”", "草の中の小さな声：「{}」"],
    ["Au fond de la salle, un feu se rallume. La machine se met en marche.", "At the far end of the hall, a fire comes back to life. The machine starts up.", "広間の奥で火がもどる。機械が動き出した。"],
    ["Deux yeux rouges vous regardent, là-haut. Un orage vient.", "Two red eyes watch you from above. A storm is coming.", "上から赤い目が二つ見ている。あらしが来る。"],
    ["Le Diable vous a pris : {}", "The Devil took from you: {}", "悪魔に取られた：{}"],
    ["Table de billes : {} points. Ton record : {}.", "Pinball: {} points. Your record: {}.", "コリントゲーム：{}点。自己記録：{}点。"],
    ["La mer se tait. Une grande ombre blanche passe sous vous.", "The sea falls silent. A great white shadow passes beneath you.", "海がしずまる。大きな白い影が足の下を通る。"],
    ["La Baleine blanche sombre. Dans son flanc, il y avait un vieux fer de harpon.", "The White Whale sinks. In its flank was an old harpoon iron.", "白鯨が沈んでいく。その脇腹には、古い銛が刺さっていた。"],
    ["La machine s'arrête. Contre la roche, là où elle s'est tue, il y a un marteau.", "The machine stops. Against the rock, where it fell silent, lies a hammer.", "機械が止まる。だまりこんだその場所に、岩にもたれて、ハンマーがある。"],
    ["Objet de légende : {}", "Legendary item: {}", "伝説の品：{}"],
    ["Le Cavalier ne passe pas le pont. Il n'en reste qu'une odeur de citrouille brûlée.", "The Horseman does not cross the bridge. Only a smell of burnt pumpkin remains.", "騎士は橋をわたらない。こげたカボチャのにおいだけが残った。"],
    ["La tornade se défait, domptée", "The tornado comes undone, tamed", "竜巻がほどけた。てなずけた"],
];

/// Les phrases de tous les pays.
fn toutes() -> impl Iterator<Item = &'static Dit> {
    DITS.iter().chain(crate::suisse::dits::DITS).chain(crate::dits_science::DITS).chain(crate::dits_ateliers::DITS).chain(crate::dits_postes::DITS)
}

fn rang(fr: &str) -> Option<&'static Dit> {
    use std::collections::HashMap;
    use std::sync::OnceLock;
    static R: OnceLock<HashMap<&'static str, &'static Dit>> = OnceLock::new();
    R.get_or_init(|| toutes().map(|d| (d[0], d)).collect()).get(fr).copied()
}

/// Cette phrase a-t-elle ses trois langues ?
pub fn connue(fr: &str) -> bool {
    rang(fr).is_some()
}

/// La phrase connue, ses « {} » remplis dans l'ordre.
pub fn dit(fr: &str, args: &[&str]) -> String {
    debug_assert!(connue(fr), "phrase sans traduction : {fr}");
    remplir(fr, args)
}

fn remplir(gabarit: &str, args: &[&str]) -> String {
    let mut out = String::with_capacity(gabarit.len() + 16);
    let mut args = args.iter();
    let mut morceaux = gabarit.split("{}");
    out.push_str(morceaux.next().unwrap_or(""));
    for m in morceaux {
        out.push_str(args.next().copied().unwrap_or(""));
        out.push_str(m);
    }
    out
}

/// Ce que valent les « {} » du gabarit dans ce texte ; None s'il n'est pas de cette phrase.
fn lire<'t>(gabarit: &str, texte: &'t str) -> Option<Vec<&'t str>> {
    let mut morceaux = gabarit.split("{}");
    let mut reste = texte.strip_prefix(morceaux.next()?)?;
    let m: Vec<&str> = morceaux.collect();
    let mut vals = Vec::with_capacity(m.len());
    for (k, bout) in m.iter().enumerate() {
        // Le dernier morceau finit le texte ; les autres s'arretent a leur premiere place.
        let a = if k + 1 == m.len() { reste.len().checked_sub(bout.len()).filter(|a| reste.ends_with(bout) && reste.is_char_boundary(*a))? } else { reste.find(bout)? };
        vals.push(&reste[..a]);
        reste = &reste[a + bout.len()..];
    }
    reste.is_empty().then_some(vals)
}

/// Le texte du serveur dans la langue `lang` (1 : anglais, 2 : japonais), ou None s'il n'est pas d'ici. `mot` traduit les
/// noms que la table ne connait pas. Une ligne a cliquer garde sa commande.
pub fn traduire(texte: &str, lang: u8, mot: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let l = lang as usize;
    if l == 0 || l > 2 {
        return None;
    }
    if let (Some(a), true) = (texte.find("§|"), texte.starts_with("§{")) {
        let dedans = texte[a + "§|".len()..].strip_suffix("§}")?;
        return traduire(dedans, lang, mot).map(|t| format!("{}§|{t}§}}", &texte[..a]));
    }
    if let Some(d) = rang(texte) {
        return Some(d[l].to_string());
    }
    // La phrase au plus long texte fixe d'abord : « {} : {} » ne doit pas prendre la place d'une autre.
    let fixe = |d: &Dit| d[0].replace("{}", "").len();
    let (d, vals) = toutes().filter(|d| d[0].contains("{}")).filter_map(|d| lire(d[0], texte).map(|v| (d, v))).max_by_key(|(d, _)| fixe(d))?;
    // Deux « {} » et presque rien autour : il faut au moins reconnaitre le premier mot.
    if fixe(d) <= 3 && !vals.first().is_some_and(|v| rang(v).is_some()) {
        return None;
    }
    let dits: Vec<String> = vals.iter().map(|v| rang(v).map(|d| d[l].to_string()).or_else(|| mot(v)).unwrap_or_else(|| v.to_string())).collect();
    Some(remplir(d[l], &dits.iter().map(|s| s.as_str()).collect::<Vec<_>>()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_phrase_a_ses_trois_langues() {
        let mut vus = std::collections::HashSet::new();
        for d in toutes() {
            assert!(vus.insert(d[0]), "deux fois : {}", d[0]);
            let n = d[0].matches("{}").count();
            assert!(d.iter().all(|t| !t.is_empty() && t.matches("{}").count() == n), "{}", d[0]);
        }
    }

    /// Ce que le jeu montre par un nom de table : les matieres, les corps de la chimie, les tailles, les machines et leurs refus, les
    /// modeles de pieces, les couleurs de l'acier, les finitions. Une main qui clique au hasard n'y passe pas toujours.
    #[test]
    fn les_tables_du_jeu_ont_leurs_trois_langues() {
        use crate::ateliers::{Refus, CATEGORIES, GENRES, MACHINES, PROPOS};
        use crate::craft::{need_name, ANY_COAL, ANY_EGG, ANY_LOG, ANY_PLANKS, ANY_STONE, ANY_WOOD_SLAB};
        use crate::science::{matieres::MATIERES, substances::SUBSTANCES, taille::TAILLES};
        let mut l: Vec<&str> = MATIERES.iter().map(|m| m.nom).chain(SUBSTANCES.iter().map(|s| s.nom)).chain(TAILLES.iter().map(|t| t.nom)).collect();
        for m in &MACHINES {
            l.extend([m.nom, m.metier]);
            l.extend(m.procede);
        }
        l.extend(CATEGORIES.iter().chain(&GENRES).chain(&PROPOS));
        let familles = [ANY_COAL, ANY_EGG, ANY_LOG, ANY_PLANKS, ANY_STONE, ANY_WOOD_SLAB].map(need_name);
        l.extend(familles.iter().map(|n| n.as_str()));
        l.extend(crate::forge::COULEURS.iter().map(|c| c.1));
        l.extend(crate::forge::BAINS.iter().map(|b| b.0));
        l.extend([Refus::TropFin, Refus::TropGrand, Refus::Matiere, Refus::Forme, Refus::Trait, Refus::Vide, Refus::ALaMain, Refus::SansOutil, Refus::AuFeu].map(Refus::dit));
        // Les finitions, telles que leur code les nomme.
        l.extend(include_str!("../finitions.rs").split("met(\"").skip(1).filter_map(|s| s.split('"').next()));
        // Une piece du jeu se nomme parfois avec son rang : « Coque 3 » se dit par « Coque {} ».
        let pieces = crate::science::modeles().iter().map(|m| m.1.nom.as_str()).filter(|n| traduire(n, 1, &|_| None).is_none());
        let manque: Vec<&str> = l.into_iter().filter(|s| !connue(s)).chain(pieces).collect();
        assert!(manque.is_empty(), "phrases sans traduction : {manque:?}");
    }

    #[test]
    fn on_se_redit_dans_chaque_langue() {
        let rien = |_: &str| None;
        let t = |s: &str, l| traduire(s, l, &rien);
        assert_eq!(t("Le village a voté une grange. Le chantier s'ouvre au nord : apportez un bloc, il servira.", 1).unwrap(), "The town voted for a barn. Work begins to the north: bring a block, it will help.");
        assert_eq!(t("2 point(s) ! Bleus 5, Rouges 3", 1).unwrap(), "2 run(s)! Blues 5, Reds 3");
        assert_eq!(t("Deux arbres : fini", 1).unwrap(), "Two Trees: done");
        assert_eq!(t("Ren : bonjour", 1), None, "une conversation n'est pas une phrase du jeu");
        let lien = crate::texte::event(crate::texte::EV_RUN, "/voter 2", &dit("[ {} ]", &["une maison"]));
        assert_eq!(crate::texte::events(&t(&lien, 1).unwrap()), vec![(0, 11, crate::texte::EV_RUN, "/voter 2".to_string())]);
        // Chaque phrase se reconnait elle-meme, ses trous remplis.
        for d in toutes().filter(|d| d[0].matches("{}").count() > 0 && d[0].replace("{}", "").len() > 3) {
            let n = d[0].matches("{}").count();
            let args = ["une maison", "7", "4", "9", "2"];
            assert!(t(&dit(d[0], &args[..n]), 1).is_some(), "{}", d[0]);
        }
    }
}
