package main

import (
	"fmt"
	"io"
	"os"
	"strings"

	"aoc2026/bench"
)

type Waypoint int

const (
	Red Waypoint = iota
	Orange
	Yellow
	Green
	Blue
	Violet
	numColors
)

func part1(input string) int {
	total := 0
	at := Red

	for _, c := range input {
		next := parse(c)
		total += distance(at, next)
		at = next
	}

	return total
}

func part2(input string) int {
	var counts [numColors]int

	for _, c := range input {
		counts[parse(c)]++
	}

	total := 0
	at := Red

	for i := range numColors {
		next := (Red - i + numColors) % numColors

		for range counts[next] {
			total += distance(at, next)
			at = next
		}
	}

	return total
}

func parse(c rune) Waypoint {
	i := strings.IndexRune("roygbv", c)

	if i < 0 {
		panic(fmt.Sprintf("unknown color %q", c))
	}

	return Waypoint(i)
}

func distance(from, to Waypoint) int {
	d := int((to - from + numColors) % numColors)

	if d == 0 {
		return int(numColors)
	}

	return d
}

func main() {
	data, err := io.ReadAll(os.Stdin)

	if err != nil {
		panic(err)
	}

	input := strings.TrimRight(string(data), "\r\n")

	switch os.Args[1] {
	case "1":
		fmt.Println(part1(input))
	case "2":
		fmt.Println(part2(input))
	case "bench":
		bench.Run(input, part1, part2)
	default:
		fmt.Fprintln(os.Stderr, "usage: solve 1|2|bench < input.txt")
		os.Exit(2)
	}
}
