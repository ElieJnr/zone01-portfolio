package character

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
)

func Data() []string {
	file, err := os.Open("standard.txt")
	if err != nil {
		fmt.Println("Error opening standard.txt:", err)
		os.Exit(1)
	}
	scanner := bufio.NewScanner(file)
	var lines []string
	for scanner.Scan() {
		lines = append(lines, scanner.Text())
	}
	return lines
}
func Compare(s string) ([]int, string) {
	arguments := []rune(s)
	var tab []int
	for i := 0; i < len(arguments); i++ {
		if 32 <= arguments[i] && arguments[i] <= 126 {
			tab = append(tab, ((int(arguments[i]) - 32) * 9))
		} else {
			return nil, "No authorized character"
		}
	}
	return tab, ""
}
func Display() []string {
	count := 0
	var result []string
	if len(os.Args) == 2 && os.Args[1] != "" {
		Prototype := strings.Split(os.Args[1], "\\"+"n")
		debut := 0
		if Prototype[0] == "" && Prototype[1] == "" {
			debut = 1
		}
		for k := debut; k < len(Prototype); k++ {
			if Prototype[k] != "" {
				pos, err := Compare(Prototype[k])
				if err == "No authorized character" {
					fmt.Println("No authorized character")
					os.Exit(0)
				}
				data := Data()
				const numOfTabs = 8
				tabs := make([][]string, numOfTabs)

				for quavo := 1; quavo <= numOfTabs; quavo++ {
					for _, p := range pos {
						if p+quavo < len(data) {
							tabs[quavo-1] = append(tabs[quavo-1], data[p+quavo])
						} else {
							fmt.Println("Error: Invalid index when accessing standard.txt data")
							os.Exit(1)
						}
					}
				}
				for _, tab := range tabs {
					result = append(result, (strings.Join(tab, "")))
					result = append(result, strconv.Itoa(count))
				}
			} else {
				result = append(result, "")
				result = append(result, strconv.Itoa(count))
			}
		}
	}
	return result
}
func Affichage(s string) {
	tab := strings.Split(s, "0")
	for i := 0; i < len(tab)-1; i++ {
		fmt.Println(tab[i])
	}
}
