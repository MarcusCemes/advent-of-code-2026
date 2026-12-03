package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

func part1(input string) any {
	return "TODO"
}

func part2(input string) any {
	return "TODO"
}

func main() {
	data, err := io.ReadAll(os.Stdin)

	if err != nil {
		panic(err)
	}

	input := strings.TrimRight(string(data), "\r\n")

	if len(os.Args) == 2 && os.Args[1] == "1" {
		fmt.Println(part1(input))
	} else if len(os.Args) == 2 && os.Args[1] == "2" {
		fmt.Println(part2(input))
	} else {
		fmt.Fprintln(os.Stderr, "usage: solve 1|2 < input.txt")
		os.Exit(2)
	}
}
