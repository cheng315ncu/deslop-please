package shapes

type rater interface{ Rate() int }

type Local struct{}

func (Local) Rate() int { return 1 }

type Cached struct{ Local }

func Total() int {
	sources := []rater{Local{}, Cached{}}
	return sources[0].Rate() + sources[1].Rate()
}
