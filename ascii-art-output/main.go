package main

import (
	"fmt"
	"os"
	"strings"
)

func main() {
	if len(os.Args) <= 4 && len(os.Args) >= 2 {
		// possibilités
		//go run . [OPTION] [STRING] [BANNER] output
		//go run . [STRING] [BANNER] fs
		//go run . [OPTION] [STRING] output
		//go run . [OPTION] [BANNER]\[STRING] car output
		//go run . [STRING] ascii simple
		switch len(os.Args) {
		case 2:
			if os.Args[1] != "" {
				outpfile := "nothing"
				partie := strings.Split(os.Args[1], "\\"+"n")
				fund := "standard.txt"
				Traitement(partie, fund, outpfile)
			}
		case 3:
			if os.Args[1] != "" && (os.Args[2] == "standard" || os.Args[2] == "thinkertoy" || os.Args[2] == "shadow") {
				outpfile := "nothing"
				var fund string
				switch os.Args[2] {
				case "standard":
					fund = "standard.txt"
				case "thinkertoy":
					fund = "thinkertoy.txt"
				case "shadow":
					fund = "shadow.txt"
				}
				partie := strings.Split(os.Args[1], "\\"+"n")
				Traitement(partie, fund, outpfile)
			}
		case 4:
			option := os.Args[1]
			banner := os.Args[3]
			if os.Args[2] != "" && (banner == "standard" || banner == "thinkertoy" || banner == "shadow") && (strings.HasPrefix(option, "--output=<") && strings.HasSuffix(option, ">")) {
				debutindex := strings.Index(option, "<")
				finIndex := strings.Index(option, ">")

				if debutindex != -1 && finIndex != -1 && debutindex < finIndex {
					outpfile := option[debutindex+1 : finIndex]
					var fund string
					switch os.Args[2] {
					case "standard":
						fund = "standard.txt"
					case "thinkertoy":
						fund = "thinkertoy.txt"
					case "shadow":
						fund = "shadow.txt"
					}
					partie := strings.Split(os.Args[2], "\\"+"n")
					Traitement(partie, fund, outpfile)
				} else {
					fmt.Println("Usage: go run . [OPTION] [STRING] [BANNER]")
					fmt.Println("EX: go run . --output=<fileName.txt> something standard")
				}
			}
		}
	}
}

// 		fmt.Println("Usage: go run . [OPTION] [STRING] [BANNER]")
// 		fmt.Println("EX: go run . --output=<fileName.txt> something standard")
// 		os.Exit(0)
