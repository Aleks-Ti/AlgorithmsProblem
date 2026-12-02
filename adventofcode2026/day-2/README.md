# --- Day 2: Fulminating Farmland ---

## Eng

You ride the train to its first stop: a large farm surrounded by fields. The Elves explain that you're not actually here for anything the farm grows; apparently, this farm also collects thunder from passing storms. This explains the surprisingly rumbly crates being loaded onto the train.

In an attempt to distance yourself from the noise, you take a walk and explore some of the farm. After a few minutes, you come across some Elves tinkering with an interesting-looking robot.

From a brief conversation, you learn that the robot's job is to follow a long series of colorful waypoints, automatically watering, fertilizing, and weeding as it travels. The Elves are trying to figure out how far the robot's current program will take it.

The waypoints appear in a repeating pattern of six colors: red (r), orange (o), yellow (y), green (g), blue (b), and violet (v). The robot starts at a red waypoint. So, the first few waypoints look like this:

```bash
roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv...
```

The robot has a program (your puzzle input) which tells it which color of waypoint to go to next. The robot always goes to the very next waypoint of the indicated color. So, if the robot were at a `red` waypoint, an instruction of `o` would cause it to travel a distance of `1` (to the waypoint directly in front of it), while an instruction of `r` would cause it to travel a distance of `6` before it found the next `red` waypoint.

For example, using `^` to mark the robot's current position, suppose the robot had a program of `obbvb`:

```bash
roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
^ initial robot position

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
 ^ robot travels distance 1 to next orange waypoint

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
    ^ robot travels distance 3 to next blue waypoint

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
          ^ robot travels distance 6 to next blue waypoint

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
           ^ robot travels distance 1 to next violet waypoint

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
                ^ robot travels distance 5 to next blue waypoint
```

After these instructions, the robot has traveled a total distance of `16`.

Here are a few more examples:

A robot with program `roygbv` would travel a total distance of `11`.
A robot with program `vbgyor` would travel a total distance of `30`.
A robot with program `vvvvvv` would travel a total distance of `35`.


However, the robot's actual program is much longer. **Starting at a red waypoint, what distance would the program cause the robot to travel?**

## Ru

Вы доезжаете на поезде до первой остановки: большой фермы, окружённой полями. Эльфы объясняют, что на самом деле вы приехали вовсе не за тем, что здесь выращивают: похоже, эта ферма также собирает гром из проносящихся над ней гроз. Этим и объясняется удивительный грохот ящиков, которые грузят в поезд.
Чтобы отойти подальше от шума, вы решаете прогуляться и немного осмотреть ферму. Через несколько минут вы наталкиваетесь на эльфов, которые колдуют над любопытным на вид роботом.
Из короткого разговора вы узнаёте, что задача робота — двигаться по длинной последовательности разноцветных путевых точек, по пути автоматически поливая растения, внося удобрения и выпалывая сорняки. Эльфы пытаются выяснить, какое расстояние робот преодолеет, выполняя свою текущую программу.
Путевые точки расположены в повторяющейся последовательности шести цветов: красный (r), оранжевый (o), жёлтый (y), зелёный (g), синий (b) и фиолетовый (v). Робот начинает движение на красной путевой точке. Таким образом, начало последовательности выглядит следующим образом:

```bash
roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv...
```

У робота есть программа (это входные данные вашей головоломки), которая указывает, к путевой точке какого цвета он должен перейти следующей. Робот всегда направляется к ближайшей следующей точке указанного цвета. Например, если робот находится на `red` точке, инструкция `o` заставит его пройти расстояние `1` — до точки прямо перед ним. А при выполнении инструкции `r` ему придётся пройти расстояние `6`, прежде чем он доберётся до следующей `red` точки.
Для примера предположим, что программа робота — `obbvb`. Символом `^` отмечено его текущее положение:

```bash
roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
^ исходное положение робота

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
 ^ робот проходит расстояние 1 до следующей оранжевой точки

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
    ^ робот проходит расстояние 3 до следующей синей точки

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
          ^ робот проходит расстояние 6 до следующей синей точки

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
           ^ робот проходит расстояние 1 до следующей фиолетовой точки

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
                ^ робот проходит расстояние 5 до следующей синей точки
```

После выполнения этих инструкций робот преодолеет суммарное расстояние 16.
Вот ещё несколько примеров:
Робот с программой `roygbv` преодолеет суммарное расстояние `11`.
Робот с программой `vbgyor` преодолеет суммарное расстояние `30`.
Робот с программой `vvvvvv` преодолеет суммарное расстояние `35`.
Однако настоящая программа робота гораздо длиннее. **Если робот начинает движение на красной путевой точке, какое расстояние он пройдёт, выполнив эту программу?**
