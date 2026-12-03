app [main!] { pf: platform "https://github.com/roc-lang/basic-cli/releases/download/0.28.1/7brgwR8YUqfeGrkdfF1V4GPPN7DnP7ftqub9KcrTEZtr.tar.zst" }

import pf.OsStr
import pf.Stdin
import pf.Stdout

part1 : Str -> Str
part1 = |_input| "TODO"

part2 : Str -> Str
part2 = |_input| "TODO"

main! : List(OsStr) => Try({}, _)
main! = |args| {
	bytes = Stdin.read_to_end!()?
	input = Str.from_utf8(bytes)?.trim_end()

	match args.map(OsStr.display) {
		["1"] => Stdout.line!(part1(input))
		["2"] => Stdout.line!(part2(input))
		_ => Err(Usage("solve 1|2 < input.txt"))
	}
}
