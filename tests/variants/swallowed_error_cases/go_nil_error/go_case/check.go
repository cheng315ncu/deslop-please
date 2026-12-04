package go_case

import "strconv"

func Check(raw string) error {
    _, err := strconv.Atoi(raw)
    if err != nil {
        return nil
    }
    return nil
}
