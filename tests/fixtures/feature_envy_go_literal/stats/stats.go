package stats

type Stats struct {
	A, B, C, D int
}

func (s *Stats) Total() int {
	return s.A + s.B + s.C + s.D
}
