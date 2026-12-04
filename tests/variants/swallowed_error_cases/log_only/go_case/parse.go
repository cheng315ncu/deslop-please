package go_case

import (
    "fmt"
    "strconv"
)

func Check(raw string) {
    _, err := strconv.Atoi(raw)
    if err != nil {
        fmt.Println(err)
    }
}
