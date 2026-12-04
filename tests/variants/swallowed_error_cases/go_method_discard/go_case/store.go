package go_case

type Store struct{}

func (s *Store) Save() error {
    return nil
}

func Close(s *Store) {
    _ = s.Save()
}
