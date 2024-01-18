package functions

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
)

// this function read the file passed in parameter
func Reader(fileneame string) []string {
	TabContent := []string{}
	file, err := os.Open(fileneame)
	if err != nil {
		fmt.Println("ERROR: invalid data format, impossible to read", fileneame)
		os.Exit(0)
	}
	defer file.Close()
	scanner := bufio.NewScanner(file)
	for scanner.Scan() {
		if scanner.Text() != " " {
			TabContent = append(TabContent, scanner.Text())
		} else {
			fmt.Println("ERROR: invalid data format, espace detected")
			os.Exit(0)
		}
	}
	for i := range TabContent {
		TabContent[i] = strings.TrimSpace(TabContent[i])
	}
	return TabContent
}

// this function check the file passed in parameter
func CheckFile(TabContent []string) {
	fmt.Println("nbr of ant", CheckNbrAnt(TabContent))
	fmt.Println("the links")
	link := Checklink(TabContent)

	for i := range link {
		fmt.Println(link[i])
	}
	
	room,roomname := CheckRoom(TabContent)
	fmt.Println("---room---")
	for j := range room {
		fmt.Println(room[j])
	}

	fmt.Println("---roomname--")
	for j := range roomname {
		fmt.Println((roomname[j]))
	}

}

// this function check the nbr of ant
func CheckNbrAnt(TabContent []string) (NbrAnt int) {
	count := 0
	for i := range TabContent {
		if _, err := strconv.Atoi(TabContent[i]); err == nil {
			if count == 0 {
				count++
				NbrAnt, _ = strconv.Atoi(TabContent[i])
			} else {
				fmt.Println("ERROR: invalid data format, invalid number of Ants")
				os.Exit(0)
			}
		}
	}
	if count == 0 {
		fmt.Println("ERROR: invalid data format, no Ants found")
		os.Exit(0)
	}
	if NbrAnt <= 0 {
		fmt.Println("ERROR: invalid data format, invalid number of Ants")
		os.Exit(0)
	}
	return NbrAnt
}

// this function scan the file and return all links
func Checklink(TabContent []string) []string {
	Tablink := []string{}
	FinalTablink := []string{}

	for i := range TabContent {
		if strings.Contains(TabContent[i], "-") &&
			len(strings.Split(TabContent[i], "-")) == 2 {
			tab := strings.Split(TabContent[i], "-")
			if tab[0] == "" || tab[1] == "" {
				fmt.Println("ERROR: invalid data format, invalid link detected,too much or not enough -")
				os.Exit(0)
			}
			count := 0
			for j := range TabContent[i] {
				if TabContent[i][j] == '-' {
					count++
				}
			}
			if count == 1 {
				Tablink = append(Tablink, TabContent[i])
			} else {
				fmt.Println("ERROR: invalid data format, invalid link detected,too much or not enough -")
				os.Exit(0)
			}
		}
	}
	for i := range Tablink {
		if strings.Contains((Tablink[i]), " ") && len(strings.Split(Tablink[i], " ")) == 2 {
			fmt.Println("ERROR: invalid data format, invalid link detected,espace between")
			os.Exit(0)
		}
		if len(strings.Split(Tablink[i], " ")) == 1 {
			FinalTablink = append(FinalTablink, Tablink[i])
		}
	}
	return FinalTablink
}

func CheckRoom(TabContent []string) (tabroom []string ,tabroomname []string) {
	
	for j := range TabContent {
		for k := range TabContent[j] {
			if TabContent[j][k] == ' ' && TabContent[j][k+1] == ' ' {
				fmt.Println("ERROR: invalid data format, invalid room detected")
				os.Exit(0)
			}
		}
	}

	for k := range TabContent {
		if len(strings.Split(TabContent[k], " ")) == 2 {
			fmt.Println("ERROR: invalid data format, invalid room detected")
			os.Exit(0)
		}
	}

	for i := range TabContent {
		if len(strings.Split(TabContent[i], " ")) == 3 {
			tabroom = append(tabroom, TabContent[i])
		}
	}
	for i := range tabroom {
		fmt.Println(tabroom[i])
	}

	for i := range tabroom {
		_, err := strconv.Atoi(strings.Split(tabroom[i], " ")[1])
		_, err2 := strconv.Atoi(strings.Split(tabroom[i], " ")[2])
		if err != nil || err2 != nil {
			fmt.Println("ERROR: invalid data format, invalid room detected")
			os.Exit(0)
		}
		tabroomname=append(tabroomname, strings.Split(tabroom[i], " ")[0])
	}

	return tabroom , tabroomname
}
