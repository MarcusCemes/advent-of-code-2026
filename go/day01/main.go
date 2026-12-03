package main

import (
	"cmp"
	"fmt"
	"io"
	"maps"
	"os"
	"slices"
	"strconv"
	"strings"
)

func part1(input string) any {
	return run(input, false)
}

func part2(input string) any {
	return run(input, true)
}

func run(input string, desc bool) int {
	m := make(map[int]int)

	for line := range strings.SplitSeq(input, "\n") {
		n, err := strconv.Atoi(line)

		if err != nil {
			panic(err)
		}

		m[n]++
	}

	keys := slices.Collect(maps.Keys(m))

	slices.SortFunc(keys, func(a, b int) int {
		if desc {
			return cmp.Compare(m[a], m[b])
		}

		return cmp.Compare(m[b], m[a])
	})

	top3 := keys[:min(3, len(keys))]
	result := 1

	for _, v := range top3 {
		result *= v
	}

	return result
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
	default:
		fmt.Fprintln(os.Stderr, "usage: solve 1|2 < input.txt")
		os.Exit(2)
	}
}
