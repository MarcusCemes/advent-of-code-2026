package main

import (
	"fmt"
	"io"
	"os"
	"strings"

	"aoc2026/bench"
)

func part1(input string) int {
	return 0
}

func part2(input string) int {
	return 0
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
