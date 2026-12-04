package shapes

type number interface {
	~int | ~int64 | ~float64
}

func Sum[T number](values []T) T {
	var total T
	for _, value := range values {
		total += value
	}
	return total
}
