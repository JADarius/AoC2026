CC = gcc
CCFLAGS = -Wall -Wextra -O3

build: part1 part2

part1: main.c
	$(CC) -o $@ $^ $(CCFLAGS) -D FIRST_PART

part2: main.c
	$(CC) -o $@ $^ $(CCFLAGS) -D SECOND_PART

clean:
	rm -f part1 part2

.PHONY: build clean
