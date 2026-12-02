# --- Day 1: Dusty Shed ---

## Eng

"So, you know how we've been having such bad weather?" The Elf's hat is almost blown off her head as she leads you further into the outskirts of the North Pole complex. "The planes haven't been able to fly for a while, which means we're getting quite low on supplies. If we don't get new parts soon, we won't have time to make all the presents for Christmas!"

She leads you around a corner and toward a building you've never been inside. "Of course, we haven't always used planes." You almost trip over a long piece of metal as she slowly pushes open a rusty door on the side of the building. It takes your vision a few moments to adjust to the darkness; at first, all you can make out is dust and cobwebs.

"That brings us to our backup plan." You finally manage to resolve the large machine in the middle of the room: it's a giant Christmas train! Elves are hurriedly cleaning, organizing, loading, and otherwise preparing the train for immediate departure.

The Elf carefully leads you through the chaos. "There's an old rail network that reaches enough of the important facilities near here to get us what we need, if you're quick." Clearly, the Elves have already decided that you will be going on this mission.

To save Christmas, the Elves need you to return with the supplies they need by December 12th.

Collect stars by solving puzzles. Two puzzles will be made available on each day; the second puzzle is unlocked when you complete the first. Each puzzle grants one star. Good luck!

There are only six more types of things that the Elves need to find and load on the train before it can depart. All of the crates, tanks, boxes, and bins are labeled with the ID number of the type of thing they contain; the Elves have even found a list of each container's ID number (your puzzle input) for you to reference.

Unfortunately, although there was clearly a careful inventory management system at work here once, those records seem to have been lost, and so nobody remembers what each ID actually means.

You approach a group of Elves searching for the contraptions, gizmos, and apparatuses. They have had no luck searching through the hundreds of crates, but one of the Elves seems to recall that they used to have a lot of apparatuses and gizmos and contraptions.

Maybe there's a faster way to find what they're looking for: identify the three most common IDs in the list. For example:

```bash
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
```

In this list, the three most common IDs are 76, 57, and 43. Surely, these are the IDs for the gizmos, contraptions, and apparatuses! (Multiplying these IDs together gives 186276.)

Analyze your list of IDs. What do you get if you multiply together the three IDs which appear most often?

## Ru

— Знаете, погода у нас в последнее время совсем скверная… — Эльфийке чуть не сносит шапку с головы, пока она ведёт вас всё дальше по окраинам комплекса на Северном полюсе. — Самолёты уже некоторое время не могут летать, поэтому наши запасы почти на исходе. Если мы в ближайшее время не получим новые детали, то не успеем изготовить все подарки к Рождеству!
Она заводит вас за угол и подводит к зданию, в котором вы ещё никогда не бывали.
— Впрочем, самолёты мы использовали не всегда.
Она медленно отворяет ржавую дверь в боковой стене здания, и вы чуть не спотыкаетесь о длинный кусок металла. Глазам требуется несколько мгновений, чтобы привыкнуть к темноте; поначалу вы различаете лишь пыль и паутину.
— А вот и наш запасной план.
Наконец вам удаётся разглядеть огромный механизм посреди помещения: это гигантский рождественский поезд! Эльфы в спешке убирают, наводят порядок, загружают вещи и всячески готовят поезд к немедленному отправлению.
Эльфийка осторожно проводит вас через всю эту суматоху.
— Здесь неподалёку есть старая железнодорожная сеть. Она соединяет достаточно важных объектов, чтобы мы могли получить всё необходимое, если вы поторопитесь.
Похоже, эльфы уже решили, что отправляться в эту экспедицию придётся именно вам.
Чтобы спасти Рождество, вам нужно вернуться с необходимыми припасами к 12 декабря.
Решайте головоломки и собирайте звёзды. Каждый день будут открываться две головоломки; вторая станет доступна после решения первой. За каждую головоломку даётся одна звезда. Удачи!
Эльфам осталось найти и погрузить на поезд всего шесть видов вещей — и он сможет отправиться. На всех ящиках, цистернах, коробках и контейнерах указан идентификатор (ID) типа содержимого. Эльфы даже нашли список идентификаторов всех контейнеров (это входные данные вашей головоломки), чтобы вам было проще сверяться.
К сожалению, хотя когда-то здесь явно действовала продуманная система складского учёта, соответствующие записи, похоже, утеряны, и теперь никто не помнит, что на самом деле означает каждый идентификатор.
Вы подходите к группе эльфов, которые ищут приспособления, штуковины и аппараты. Они уже безуспешно перерыли сотни ящиков, но один из эльфов, кажется, припоминает, что раньше у них было очень много аппаратов, штуковин и приспособлений.
Возможно, есть способ найти нужное быстрее: определить три идентификатора, которые встречаются в списке чаще всего. Например:

```bash
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
```

В этом списке чаще всего встречаются идентификаторы 76, 57 и 43. Наверняка именно они обозначают штуковины, приспособления и аппараты! (Если перемножить эти идентификаторы, получится 186276.)
Проанализируйте свой список идентификаторов. Какое число получится, если перемножить три идентификатора, которые встречаются в нём чаще всего?
