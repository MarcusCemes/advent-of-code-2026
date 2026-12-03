package main

import (
	"cmp"
	"fmt"
	"io"
	"os"
	"slices"
	"strconv"
	"strings"

	"aoc2026/bench"
)

func part1(input string) int {
	return run(input, true)
}

func part2(input string) int {
	return run(input, false)
}

func run(input string, desc bool) int {
	counts := make(map[int]int)

	for line := range strings.SplitSeq(input, "\n") {
		n, err := strconv.Atoi(line)

		if err != nil {
			panic(err)
		}

		counts[n]++
	}

	type entry struct{ value, count int }

	entries := make([]entry, 0, len(counts))

	for value, count := range counts {
		entries = append(entries, entry{value, count})
	}

	slices.SortFunc(entries, func(a, b entry) int {
		if desc {
			a, b = b, a
		}

		return cmp.Compare(a.count, b.count)
	})

	product := 1

	for _, e := range entries[:min(3, len(entries))] {
		product *= e.value
	}

	return product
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
