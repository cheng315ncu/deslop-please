package app

import "example.com/demo/stats"

type Report struct {
	title string
}

func (r Report) Sum(s *stats.Stats) int {
	return s.A + s.B + s.C + s.D
}
