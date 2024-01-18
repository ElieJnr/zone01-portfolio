package main

import (
	"lem-in/functions"
)

func main() {
	functions.CheckFile(functions.Reader("test.txt"))

	// essai := strings.Split("12  34 56", " ")
	// fmt.Println("_____")
	// for i := range essai {
	// 	fmt.Println(essai[i])
	// }
}
