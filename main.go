package main

import (
	"character/character"
	"fmt"
)

func main() {
	pos := (character.Compare())
	data := character.Data()
	for j := 0; j < len(pos); j++ {
		for i := 0; i < 7; i++ {
			fmt.Println(data[pos[j]+i])
		}
	}
}
