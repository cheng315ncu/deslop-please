package app

import "example.com/demo/stats"

func Build(n int) stats.Stats {
	return stats.Stats{A: n + 1, B: n * 2, C: n - 3, D: n / 4}
}
