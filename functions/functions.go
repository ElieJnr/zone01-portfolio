package Aaw

import (
	"bufio"
	"bytes"
	"fmt"
	"os"
	"strings"
)

// this function displays the corresponding ascii representation of sentence
func Display(a []string, t [][]int) string {
	var output bytes.Buffer
	for _, b := range t {
		if b[0] == -1 {
			output.WriteString("\n")
		} else {
			for i := 1; i < 9; i++ {
				for _, j := range b {
					output.WriteString(a[j+i])
				}
				output.WriteString("\n")
			}
		}
	}
	return output.String()
}

// finder is a function that returns the corresponding lines of each character of the sentence
// written by the user
func Finder(str string) (nn [][]int) {
	str = strings.ReplaceAll(str, "\r\n", "\n")
	t := strings.Split(str, "\\n")
	start := 0
	if t[0] == "" && t[1] == "" {
		start = 1
	}
	var n []int
	for i := start; i < len(t); i++ {
		if t[i] != "" {
			for _, v := range t[i] {
				n = append(n, (int(v-32) * 9))
			}
		} else {
			n = append(n, -1)
		}
		nn = append(nn, n)
		n = nil
	}
	return
}

// this function verify if the sentence written by the user is actually printable in ascii
func IsPrintable(s string) bool {
	for _, v := range s {
		if (v < 32 || v > 127) && (v != 13 && v != 10) {
			return false
		}
	}
	return true
}

// this function returns the content of the file written as a parameter
func Open_File(s string) (t []string) {
	file, err := os.Open("./banner/" + s + ".txt")
	if err != nil {
		fmt.Println("Error:", err)
	}
	defer file.Close()
	scn := bufio.NewScanner(file)
	for scn.Scan() {
		t = append(t, scn.Text())
	}
	return
}
