package go_case

import (
    "fmt"
    "net/http"
    "os"
)

func Greet(w http.ResponseWriter) {
    fmt.Fprintf(w, "hello")
}

func Usage() {
    fmt.Fprintln(os.Stderr, "usage: failure")
}
