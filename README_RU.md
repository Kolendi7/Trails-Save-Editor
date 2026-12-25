# Trails Save Editor

[English](README.md) · **Русский**

Редакторы сохранений для **The Legend of Heroes: Trails** на ПК (Steam). Выбираете игру и слот, меняете что нужно и
записываете обратно. Редактор показывает всё так же, как игра (значки предметов, портреты персонажей, рисунки врагов,
названия и разделы из самой игры), и пересчитывает контрольную сумму — игра загружает изменённое сохранение как своё.

| Программа | Игры | Сохранения |
|---|---|---|
| **SE-Calvard** — `Calvard-SaveEditor.exe` | Trails through Daybreak · Trails through Daybreak II · Trails beyond the Horizon | `Saved Games\Falcom\Kuro`, `Kuro2`, `Kai` (`user.dat`) |
| **SE-Crossbell** — `Crossbell-SaveEditor.exe` | Trails from Zero · Trails to Azure | `Saved Games\Falcom\Zero`, `Ao` (`savedata.dat`) |
| **SE-Liberl** — `Liberl-SaveEditor.exe` | Trails in the Sky 1st Chapter · Trails in the Sky 2nd Chapter | `Saved Games\Falcom\Trails in the Sky …\savedata` (`user.dat`, `savedata`) |
| **SE-Erebonia** — `Erebonia-SaveEditor.exe` | Trails of Cold Steel I · II · III · IV · Trails into Reverie | `Saved Games\Falcom\ed8`, `ed8_2`, `ed8_psv3`, `ed8_psv4`, `ed8_psv5` (`saveNNN.dat`) |
| **SE-Nayuta** — `Nayuta-SaveEditor.exe` | The Legend of Nayuta: Boundless Trails | `Saved Games\Falcom\Nayuta` (`savedata.dat`) |

Интерфейс программ — на английском.

## Содержание

- [Скачать и запустить](#скачать-и-запустить)
- [SE-Calvard](#se-calvard)
- [SE-Crossbell](#se-crossbell)
- [SE-Liberl](#se-liberl)
- [SE-Erebonia](#se-erebonia)
- [SE-Nayuta](#se-nayuta)
- [Запись и резервные копии](#запись-и-резервные-копии)
- [Клавиатура и мышь](#клавиатура-и-мышь)
- [Командная строка](#командная-строка)
- [Полезно знать](#полезно-знать)
- [Сборка из исходников](#сборка-из-исходников)
- [Лицензия](#лицензия)

## Скачать и запустить

1. Скачайте архив для своих игр в [Releases](../../releases) и распакуйте куда угодно.
2. `data.dat` должен лежать рядом с exe: в нём значки предметов, портреты, рисунки врагов и таблицы игр. Без него
   редактор не покажет предметы, персонажей и врагов.
3. Запустите редактор, щёлкните по обложке игры и нажмите на ней **Continue** (или просто дважды щёлкните по обложке).
   Папка сохранений находится сама (`C:\Users\<имя>\Saved Games\Falcom\…`); **Browse…** над списком слотов — выбрать
   другую, а файл сохранения можно просто перетащить на окно.
4. Выберите слот слева — у каждого видны глава, место и время игры.
5. Внесите изменения и нажмите **Save to this slot** или **Save to new slot**.

Перед записью закройте игру или выйдите в её главное меню — игра держит слоты открытыми.

![Выбор игры](docs/screenshot_calvard_games.jpg)

## SE-Calvard

Trails through Daybreak, Daybreak II и Trails beyond the Horizon — одна программа, игра выбирается при запуске. На экране
выбора есть и Trails beyond the Horizon II, но она ещё не вышла, и открыть её нельзя.

### General — общее

![General](docs/screenshot_calvard_general.jpg)

Вкладка выглядит как записная книжка самой игры, в её текстурах. В Daybreak II и Horizon книжки переключаются (Ван / Свин и
Надия; Ван / Рин / Кевин); первой открывается книжка того, кем играют в этом сохранении.

- **Валюта** — мира, S-Tokens или G-Tokens, жетоны казино.
- **Сложность** — Command Battle (Very Easy … Nightmare) и Field Battle (Easy … Hard).
- **Total SP** и **Office Rank** — ранг считается по SP так же, как в игре; «?» показывает пороги и награды.
- **L.G.C.** — шкалы Law, Gray и Chaos с уровнями и диаграммой игры.
- **Сепит** — Earth, Water, Fire, Wind, Time, Space, Mirage и Sepith Mass.
- **New Game+** — отмечает сохранение как второе прохождение: обучение пропускается. Ничего не переносится.
- Найденные **Геннезисы** (Daybreak, Daybreak II).
- **Время игры** — часы, минуты, секунды.

На этой вкладке число можно ввести или потянуть мышью влево-вправо; на остальных вкладках числа вводятся.

### Party — отряд

![Party](docs/screenshot_calvard_party.jpg)

Списки карточек: **In party** (4 места в бою), **Support** (поддержка), **Reserve** (запас) и **Can be added** (можно
добавить). Щелчок по названию списка сворачивает его. Перетащите карточку на другую или щёлкните по двум — они
поменяются местами; щелчок по карточке и затем по пустому месту «+» — переставить. Карточка, брошенная в *Can be added*,
убирает персонажа из отряда. Вана убрать нельзя.

- **Guest/Extra** — два места справа в *In party*. Туда можно поставить любого, кроме Вана; в бою он действует сам. Това и
  Лапис (Horizon) ставятся только туда.
- Кто по сюжету ещё не присоединился, получает уровень Вана с опытом и параметрами, какие дала бы сама игра.
- Часть персонажей спрятана; показать их и номера персонажей (ID) — *About*.
- «⚠ no record» — персонаж есть в данных игры, но записи в сохранении у него нет; игра с ним может упасть.

### Items — предметы

![Items](docs/screenshot_calvard_items.jpg)

Все предметы со значками и количеством, в разделах самой игры: Items, Droplets, Cooking, Weapons, Armor, Accessories,
Quartz, Materials, Key, Holo Cores и DLC.

- Поиск по названию; щелчок по названию — описание предмета.
- Снимите **In inventory**, чтобы увидеть все предметы и добавить те, которых нет.
- **Set value: All "0" / "1" / "max"** — сразу всем видимым предметам; *max* — предел предмета в игре.
- **DLC** — 1 у набора кладёт его содержимое в инвентарь (например, *Costume: Fox* — *Fox Ears* и *Fox Tail*), даже
  если DLC не куплен; 0 — убирает.
- Служебные записи игры (запасные места, отладочное и гостевое снаряжение, значок ◆) скрыты; показать —
  *About → Show internal items*.

### Battle — журнал врагов

![Battle](docs/screenshot_calvard_monsters.jpg)

Журнал врагов по местам:

- слева — папки мест (жёлтая закрашенная — записаны все) и враги с галкой «записан»;
- справа — карточка врага: портрет, Base Lv, **HP, EXP, STR, DEF, ATS, ADF, SPD**, слабости к стихиям (Time, Space и
  Mirage — там, где их показывает игра), сепит и предметы с шансом выпадения.
  Пока враг не записан, его числа — «?», как в игре.

Числа считаются по формулам игры для **сложности**, выбранной над списком (по умолчанию — сложность сохранения); они
сверены с экранами Enemy Data в игре. Галка записывает врага в журнал с тем уровнем, который ставит игра; достижения
за журнал и их счётчик меняются вместе с ней. «Log all» и «Clear all» — сразу для всего журнала.

### Fishing — рыбалка

![Fishing](docs/screenshot_calvard_fishing.jpg)

Daybreak II и Horizon: блокнот рыбалки. Для каждой рыбы — поймана или нет, ранг A, рекордная длина и сколько поймано;
на первой странице — снасти и весь блокнот. Галка в списке — рыба поймана с рангом A, прочерк — без ранга A.
Ранг A игра выводит из рекорда, редактор следует тому же правилу.

### Achievements — достижения

![Achievements](docs/screenshot_calvard_achievements.jpg)

Как экран Reward в игре: **In progress**, **Completed** и **Claimed**, по разделам, со счётчиками и наградами.
Щелчок по квадрату — выполнить достижение или снять отметку; правый щелчок по выполненному — награда забрана (саму
награду забирают в игре).

## SE-Crossbell

Trails from Zero и Trails to Azure.

![Выбор игры](docs/screenshot_crossbell_games.jpg)

### General — общее

![General](docs/screenshot_crossbell_general.jpg)

Блокнот Ллойда разворотом.

- **Detective Notebook** — DP и ранг детектива. Правка DP ставит и ранг, который показывает игра.
- **Мира** и **жетоны**, **сложность**, **время игры**.
- **Сепит** — Earth, Water, Fire, Wind, Time, Space и Mirage.
- **Combat Notebook** — проведённые бои, победы и другие счётчики.
- **Fishing Notebook** — что поймано; в Azure ещё медали рыбацких дуэлей, щелчок ставит или убирает медаль.
- **New Game+** — отмечает сохранение как второе прохождение: в финале открывается то, чего нет в обычной игре (задание
  Strange Phenomenon in the Geofront в Zero; Scarlet Wetlands и запертые проходы в Azure).

### Party — отряд

![Party](docs/screenshot_crossbell_party.jpg)

**In party** (4 места), **Reserve** (до 4) и **Can be added** (присоединившиеся персонажи) — перетаскивание так же,
как в SE-Calvard. Гостей (KeA, Ренн…) добавляет и убирает сюжет.

### Items — предметы

![Items](docs/screenshot_crossbell_items.jpg)

Все предметы со значками и количеством в разделах игры, поиск по названию, описания, **In inventory** и
**Set value: All "0" / "1" / "max"**.

### Combat — журнал врагов

![Combat](docs/screenshot_crossbell_monsters.jpg)

Combat Notebook по местам: рисунок и описание врага, уровень, HP, EXP, STR, DEF, ATS, ADF, SPD и сопротивление
стихиям для выбранной сложности. Галка — запись полная, прочерк — частичная; в *Information Recorded* считаются только
полные, как в игре.

### Fishing — рыбалка

![Fishing](docs/screenshot_crossbell_fishing.jpg)

Fishing Note: что поймано, рекорд и сколько раз; бледный текст — где и на какую наживку ловится рыба. В Trails to
Azure есть ещё страница TOP с медалями рыбацких дуэлей — медаль это и победа в дуэли, и предмет.

### System Record — записи

![System Record](docs/screenshot_crossbell_record.jpg)

Записи игры: щелчок по значку — получить или убрать; при наведении — название и описание.

## SE-Liberl

Trails in the Sky 1st Chapter и 2nd Chapter (ремейки).

### General — общее

![General](docs/screenshot_liberl_general.jpg)

Книжка брейсера, как в игре.

- **Ранг** и **Total BP** — ранг считается по BP.
- **Мира**, медали (2nd Chapter), **сложность** и **сепит**.
- **Поручения, победы, побеждённые враги** и **время игры**. Время и сложность в описании слота игра обновит при следующем
  сохранении.
- **New Game+** — отмечает сохранение как второе прохождение: обучение пропускается. Уровень врагов остаётся прежним.
- Правая страница — текст игры: история Эстель до главы слота (1st Chapter) или устав гильдии (2nd Chapter).

### Party — отряд

![Party](docs/screenshot_liberl_party.jpg)

Порядок отряда с тем же перетаскиванием, что в других редакторах. Персонаж, добавленный раньше, чем он появится в сюжете,
получает уровень Эстель с опытом и параметрами, какие дала бы сама игра. «⚠ guest» — с таким в отряде игра может упасть.
Часть персонажей спрятана; показать их — *About*.

### Items — предметы

![Items](docs/screenshot_liberl_items.jpg)

Любые предметы по вкладкам меню Item игры, со значками игры, поиск, описания, **In inventory** и
**Set value: All "0" / "1" / "max"**.
Наборы DLC кладут своё содержимое в инвентарь, как в SE-Calvard.

### Enemies — журнал врагов

![Enemies](docs/screenshot_liberl_monsters.jpg)

Enemy List как на экране игры: HP, STUN, EXP и параметры для выбранной сложности, стихии, сопротивления статусам,
добыча и модель врага. Галка записывает врага; пока не записан — числа «?».

### Fishing — рыбалка

![Fishing](docs/screenshot_liberl_fishing.jpg)

2nd Chapter: что поймано, сколько, рекорд и ранг A; *Fish Caught* — итоги и удочки.

### Achievements — достижения

![Achievements](docs/screenshot_liberl_achievements.jpg)

Щелчок по квадрату — выполнить достижение или снять отметку; ползунок — счётчик его условия.

## SE-Erebonia

Trails of Cold Steel I–IV и Trails into Reverie. Страницы Note нарисованы текстурами самой игры.

![Выбор игры](docs/screenshot_erebonia_games.jpg)

### General — общее

![General, Cold Steel](docs/screenshot_erebonia_general.jpg)

![General, Cold Steel IV](docs/screenshot_erebonia_general_cs4.jpg)

![General, Reverie](docs/screenshot_erebonia_general_reverie.jpg)

- **Note → Main** — страница студента (Cold Steel I, II), карточка инструктора (III), Special Ops. (IV) или три книжки: Рина,
  Ллойда и Руфуса (Reverie). Ранг следует за AP (в Reverie — за RP), «?» показывает пороги и награды; в Cold Steel III и IV
  рейтинг, ступень и медали связаны.
- **Боевые записи** — бои, победы, Link Attacks, Bursts и остальное.
- **Мира**, жетоны казино (Cold Steel IV), U-Material и Phantasmal Shards (Reverie), **сложность**, **сепит**, **время игры**.
- **New Game+** — открывает то, чего нет в обычной игре: другой список обмена (Cold Steel I), три находки и сцены Black
  Records (II), оружие из Black Zemurian Ore уже в главе 4 (III). В Cold Steel IV и Reverie только пропускается обучение.

### Party — отряд

![Party](docs/screenshot_erebonia_party.jpg)

**In party**, **Support** (Cold Steel III, IV, Reverie), **Reserve** и **Can be added** — перетаскивание так же, как в других
редакторах. В Cold Steel IV и Reverie есть два места **Guest/Extra**, поставить туда можно любого.

### Items — предметы

![Items](docs/screenshot_erebonia_items.jpg)

Любые предметы по вкладкам меню Item игры, со значками, поиск, описания, наборы DLC, **In inventory** и **Set value**.

### Battle — журнал врагов

![Battle](docs/screenshot_erebonia_monsters.jpg)

Журнал врагов как Monster Guide игры: уровень, HP, EXP и параметры для выбранной сложности, стихии, сепит, предметы, Unbalance и
Status Efficacy. Галка — запись полная, прочерк — частичная. *Record* — боевые записи.

### Fishing — рыбалка

![Fishing](docs/screenshot_erebonia_fishing.jpg)

Fishing Book: рекорд, сколько поймано, эффект, награды по размеру и места (бледно — где ещё ловится). *Record* — Times Fished, очки
и ранг рыболова, удочки. Галка ставит самый крупный размер и все места, которые вмещает книга.

## SE-Nayuta

The Legend of Nayuta: Boundless Trails.

### General — общее

![General](docs/screenshot_nayuta_general.jpg)

**Уровень** — HP, STR, DEF, INT и опыт меняются за ним по формулам игры, — **мира**, **сложность**, **New Game+** и **время
игры**. Справа — сколько собрано: медали, задания, снаряжение, враги, блюда и остальное.

### Items — предметы

![Items](docs/screenshot_nayuta_items.jpg)

Снаряжение, заклинания, блюда, продукты, коллекция и сюжетные предметы, со значками, поиском и описаниями. У предмета
коллекции галка — отдан в музей.

### Enemies — журнал врагов

![Enemies](docs/screenshot_nayuta_enemies.jpg)

Журнал врагов по местам и временам года; в карточке — фото, уровень, HP, STR, DEF, мира и добыча.

### Achievements — достижения

![Achievements](docs/screenshot_nayuta_achievements.jpg)

Щелчок по значку — получить достижение или убрать.

## Запись и резервные копии

- **Save to this slot** — записать изменения в выбранный слот.
- **Save to new slot** — записать в слот, который вы выберете; занятый слот перезаписывается. Предлагаются только
  обычные слоты игры — автосохранения, Clear Data и Backup подписаны в списке слотов.
- **Discard changes** — вернуть всё, как было при открытии слота.
- Перед каждой записью слот копируется в папку **`Backups`** рядом с программой (`Backups\<игра>\<слот>_<дата>_<время>`;
  *About* открывает её) — любой слот можно вернуть, скопировав его обратно.
- Контрольные суммы пересчитываются, а записанный файл перечитывается и сверяется, прежде чем редактор сообщит
  об успехе.

## Клавиатура и мышь

| Клавиши | Действие |
|---|---|
| Ctrl+S | Записать в этот слот |
| Ctrl+F | Поиск по всем вкладкам |
| Вверх / Вниз | Предыдущий / следующий слот |
| Ctrl + колесо мыши | Масштаб окна |
| Средняя кнопка мыши | Прокрутка списка (ведите мышь вверх или вниз) |

Щелчок по названию списка или по папке сворачивает их. Светлая и тёмная тема — кнопка вверху справа. При первом запуске показываются короткие подсказки (*Tips* — показать
снова).

## Командная строка

Каждый редактор работает и без окна. Команды у всех пяти одинаковые:

```
Calvard-SaveEditor list   --title horizon
Calvard-SaveEditor info   save043
Calvard-SaveEditor set    save043 mira=999999 difficulty.command=Hard
Calvard-SaveEditor export save043 save043.json
Calvard-SaveEditor import save043 save043.json --check
```

`info` показывает все значения окна и их ключи, `export` / `import` — то же через JSON, `--to <слот>` записывает в другой слот,
`--check` только показывает, что изменится. Слот — путь к его папке или файлу. Перед записью и здесь делается копия слота; если
хотя бы одно значение неверно, не записывается ничего. Полный список — `help`.

## Полезно знать

- Это неофициальные программы фанатов. Держите свои копии сохранений.
- Персонажи, предметы и сюжетное снаряжение, добавленные сильно раньше сюжета, могут запутать игру (нет модели,
  пустое оружие). Пробуйте такие правки сначала на новом слоте.
- Daybreak не хранит Total SP — игра складывает его из выполненных заданий; редактор записывает разницу в бонусы
  заданий, поэтому до первого выполненного задания SP не меняется.
- Trails from Zero и Trails to Azure загружают модели по главам сюжета: персонаж, которого в этой главе нет в отряде,
  может появиться с чужой моделью.

## Сборка из исходников

Нужны Windows, [Rust](https://rustup.rs) 1.88 или новее (edition 2024) и Visual Studio Build Tools (компилятор C++ и
Windows SDK — для значков exe).

```
cargo build --release
```

Пять программ `*-SaveEditor.exe` появятся в `target\release`.
Игровых данных в репозитории нет: положите рядом с exe `data.dat` из архива релиза.

Устройство сохранений (адреса, контрольные суммы, сжатие) описано в [docs/SAVE_FORMAT_RU.md](docs/SAVE_FORMAT_RU.md),
а в коде — в `src/calvard/save.rs`, `src/crossbell/ed7save.rs`, `src/liberl/liberl_save.rs`, `src/erebonia/save.rs` и
`src/nayuta/save.rs`; окна — в `src/*_save_main.rs` и общем `src/gui_common.rs`, командная строка — в `src/save_cli.rs`.

В исходниках есть комментарии на английском и русском: что делает каждая часть кода.

## Лицензия

Trails Save Editor сделал **Kolendi** ([Kolendi7](https://github.com/Kolendi7)).

Код распространяется по [лицензии MIT](LICENSE).

Значки кнопок (`src/icons/*.svg`, кроме `*_save.svg`) — из [Lucide](https://lucide.dev), лицензия ISC — см.
`src/icons/LICENSE`.

The Legend of Heroes, Trails through Daybreak, Trails beyond the Horizon, Trails from Zero, Trails to Azure, Trails in the
Sky, Trails of Cold Steel, Trails into Reverie и The Legend of Nayuta — товарные знаки Nihon Falcom Corporation. Проект не
связан с Nihon Falcom и не одобрен ею. Значки предметов, портреты, рисунки врагов и тексты игр в `data.dat` принадлежат Nihon Falcom, лицензия MIT на них не
распространяется.
