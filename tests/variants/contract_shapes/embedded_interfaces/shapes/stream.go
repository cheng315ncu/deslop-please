package shapes

import "io"

type readCloser interface {
	io.Reader
	io.Closer
}

type File struct{}
type Socket struct{}

func (File) Read(buffer []byte) (int, error)   { return 0, nil }
func (File) Close() error                       { return nil }
func (Socket) Read(buffer []byte) (int, error) { return 0, nil }
func (Socket) Close() error                     { return nil }

func Drain(stream readCloser) error { return stream.Close() }

func DrainBoth() error {
	_ = Drain(File{})
	return Drain(Socket{})
}
