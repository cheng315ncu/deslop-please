package shapes

type getter[T any] interface{ Get(key string) T }

type Local struct{}
type Remote struct{}

func (Local) Get(key string) int  { return 1 }
func (Remote) Get(key string) int { return 2 }

func Use[T any](source getter[T]) T { return source.Get("x") }

func Total() int { return Use[int](Local{}) + Use[int](Remote{}) }
