package character

import (
	"bufio"
	"log"
	"os"
)

func Data() []string {

	file, err := os.Open("standard.txt")
	if err != nil {
		log.Fatal(err)
	}
	defer file.Close()
	scanner := bufio.NewScanner(file)
	var lines []string
	for scanner.Scan() {
		lines = append(lines, scanner.Text())
	}
	if err := scanner.Err(); err != nil {
		log.Fatal(err)
	}
	return lines
}
func Compare() []int {
	arguments := []rune(os.Args[1])
	var tab []int
	for i := 0; i < len(arguments); i++ {
		if 32 <= arguments[i] && arguments[i] <= 176 {
			tab = append(tab, ((int(arguments[i]) - 32) * 9))
		}
	}
	return tab
}
