# Notes for part 2

For checking rotations divide our big field into sub-squares with a side of N (min. 2):

```
.........
...#.....   .#...
......#..   ....#
.........   .....
..#......   #....
.....#...   ...#.
.........
.........
```

For each square of N there is N-1 possible ways to fit a rotated square:

For N = 5:


```
i = 0

#...#
.....
.....
.....
#...#
```

```
i = 1

.#...
....#
.....
#....
...#.
```

```
i = 2

..#..
.....
#...#
.....
..#..
```

```
i = 3

...#.
#....
.....
....#
.#...
```

So for each `i` apply this to (x, y):

```
Where end = N - 1:

(0, i)
(i, end)
(end - i, 0)
(end, end - i)
```
