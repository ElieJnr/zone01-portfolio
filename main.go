package main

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
func Compare() string {
	arguments := []rune(os.Args[1:])
}
