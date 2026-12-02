package go_case

type Store struct{}

func (s *Store) Load() (int, error) {
    return 0, nil
}

func Count(s *Store) int {
    n, err := s.Load()
    if err != nil {
        return 0
    }
    return n
}
