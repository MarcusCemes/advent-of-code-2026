// Package bench times a solution by calling it many times.
package bench

import (
	"fmt"
	"slices"
	"time"
)

// The results go here, so the compiler cannot skip the work.
var sink int

// Run calls both parts for about one second each.
// For each part it prints: part number, median nanoseconds, number of calls.
func Run(input string, parts ...func(string) int) {
	for i, part := range parts {
		sink = part(input) // Warm up.

		if sink == 0 {
			fmt.Println(i+1, "TODO")
			continue
		}

		var times []time.Duration

		for start := time.Now(); len(times) == 0 || time.Since(start) < time.Second; {
			t := time.Now()
			sink = part(input)
			times = append(times, time.Since(t))
		}

		slices.Sort(times)
		fmt.Println(i+1, times[len(times)/2].Nanoseconds(), len(times))
	}
}
