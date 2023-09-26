package main

import (
	"character/character"
	"fmt"
	"os"
	"strings"
)

func main() {
	Prototype := strings.Split(os.Args[1], "\\"+"n")
	debut := 0
	if Prototype[0] == "" && Prototype[1] == "" {
		debut = 1
	}
	fmt.Println(len(Prototype))
	for k := debut; k < len(Prototype); k++ {
		if Prototype[k] != "" {
			pos := character.Compare(Prototype[k])
			data := character.Data()
			const numOfTabs = 8
			tabs := make([][]string, numOfTabs)

			for quavo := 1; quavo <= numOfTabs; quavo++ {
				for _, p := range pos {
					tabs[quavo-1] = append(tabs[quavo-1], data[p+quavo])
				}
			}

			for _, tab := range tabs {
				fmt.Println(strings.Join(tab, ""))
			}
		} else {
			fmt.Println("")
		}
	}
}
