app [main!] { pf: platform "https://github.com/roc-lang/basic-cli/releases/download/0.28.1/7brgwR8YUqfeGrkdfF1V4GPPN7DnP7ftqub9KcrTEZtr.tar.zst" }

import pf.Monotonic
import pf.OsStr
import pf.Stdin
import pf.Stdout

part1 : Str -> U64
part1 = |input| {
	var $total = 0
	var $at = Colour.Red

	for colour in parse(input) {
		$total = $total + $at.distance_to(colour)
		$at = colour
	}

	$total
}

part2 : Str -> U64
part2 = |input| {
	var $counts = List.repeat(0, 6)

	for colour in parse(input) {
		$counts = $counts.update(colour.index(), |n| n + 1) ?? $counts
	}

	var $total = 0
	var $at = Colour.Red

	for colour in [Colour.Red, Colour.Violet, Colour.Blue, Colour.Green, Colour.Yellow, Colour.Orange] {
		count = $counts.get(colour.index()) ?? 0

		if count > 0 {
			$total = $total + $at.distance_to(colour) + (count - 1) * 6
			$at = colour
		}
	}

	$total
}

parse : Str -> List(Colour)
parse = |input| input.to_utf8().map(Colour.from_byte)

Colour := [Red, Orange, Yellow, Green, Blue, Violet].{
	from_byte : U8 -> Colour
	from_byte = |byte| match byte {
		'r' => Red
		'o' => Orange
		'y' => Yellow
		'g' => Green
		'b' => Blue
		'v' => Violet
		_ => crash "unknown colour"
	}

	index : Colour -> U64
	index = |colour| match colour {
		Red => 0
		Orange => 1
		Yellow => 2
		Green => 3
		Blue => 4
		Violet => 5
	}

	distance_to : Colour, Colour -> U64
	distance_to = |from, to| match (to.index() + 6 - from.index()) % 6 {
		0 => 6
		d => d
	}
}

# Call one part for about one second.
# Prints: part number, median nanoseconds, number of calls.
bench! : Str, Str, (Str -> U64) => Try({}, _)
bench! = |number, input, part| {
	# Warm up.
	if part(input) == 0 {
		return Stdout.line!("${number} TODO")
	}

	start = Monotonic.now!()
	var $times = []
	# Using every result stops the compiler from skipping the work.
	var $sink = 0.U64

	while $times.is_empty() or start.elapsed!().to_nanos() < 1_000_000_000 {
		t = Monotonic.now!()
		$sink = $sink.max(part(input))
		$times = $times.append(t.elapsed!().to_nanos())
	}

	if $sink == 0 {
		return Err(NoAnswer)
	}

	sorted = $times.sort_with(|a, b| if (a < b) Before else if (a > b) After else Same)
	median = sorted.get(sorted.len() // 2) ?? 0
	Stdout.line!("${number} ${median.to_str()} ${sorted.len().to_str()}")
}

main! : List(OsStr) => Try({}, _)
main! = |args| {
	bytes = Stdin.read_to_end!()?
	input = Str.from_utf8(bytes)?.trim_end()

	match args.map(OsStr.display) {
		["1"] => Stdout.line!(part1(input).to_str())
		["2"] => Stdout.line!(part2(input).to_str())

		["bench"] => {
			bench!("1", input, part1)?
			bench!("2", input, part2)
		}

		_ => Err(Usage("solve 1|2|bench < input.txt"))
	}
}
