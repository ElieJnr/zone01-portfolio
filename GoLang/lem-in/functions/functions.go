package functions

import (
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
)

// cette partie partie permet de trouver le Start Room
func CheckStartRoom(content []string) ([]string, string) {
	var FilteredContent []string
	startroom := ""
	for i, v := range content {
		if v == "##start" {
			if i+1 < len(content) {
				coord := strings.Split(content[i+1], " ")
				if len(coord) == 3 {
					startroom = coord[0]
					FilteredContent = append(FilteredContent, content[i], content[i+1])
				} else {
					fmt.Println("ERROR: invalid data format, no Start room found")
					os.Exit(0)
				}
			} else {
				fmt.Println("ERROR: invalid data format, no Start room found")
				os.Exit(0)
			}
		}
	}
	return FilteredContent, startroom
}

// cette partie partie permet de trouver le End Room
func CheckEndRoom(content []string) ([]string, string) {
	var FilteredContent []string
	endroom := ""
	for i, v := range content {
		if v == "##end" {
			if i+1 < len(content) {
				coord := strings.Split(content[i+1], " ")
				if len(coord) == 3 {
					endroom = coord[0]
					FilteredContent = append(FilteredContent, content[i], content[i+1])
				} else {
					fmt.Println("ERROR: invalid data format, no END room found")
					os.Exit(0)
				}
			} else {
				fmt.Println("ERROR: invalid data format, no END room found")
				os.Exit(0)
			}
		}
	}
	return FilteredContent, endroom
}

// cette partie permet d'extraire le nbr de fourmis s'il existe et de verifier s'il est correcte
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
		fmt.Println("ERROR: invalid data format, no Ants found")
		os.Exit(0)
	}
	return NbrAnt
}

// cette partie permet de trier les Links
func Checklink(TabContent []string) []string {
	var FinalTablink []string
	var Tablink []string
	var UnikLink []string
	processedPairs := make(map[string]bool)
	for i := range TabContent {
		if strings.Contains(TabContent[i], "-") {
			if len(strings.Split(TabContent[i], "-")) == 2 {
				tab := strings.Split(TabContent[i], "-")
				if tab[0] == "" || tab[1] == "" {
					fmt.Println("ERROR: invalid data format, Invalid link detected, too many or too few -")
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
					fmt.Println("ERROR: invalid data format, Invalid link detected, too many or too few -")
					os.Exit(0)
				}
			} else {
				link := strings.Split(TabContent[i], " ")
				if len(link) != 3 {
					fmt.Println("ERROR: invalid data format, Invalid link detected, too many or too few -")
					os.Exit(0)
				}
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

	for _, pair := range FinalTablink {
		nums := strings.Split(pair, "-")
		sort.Strings(nums)
		normalizedPair := nums[0] + "-" + nums[1]
		if nums[0] == nums[1] {
			fmt.Println("ERROR: invalid data format, Invalid link detected, duplicate Link")
			os.Exit(0)
		}
		if _, exists := processedPairs[normalizedPair]; !exists {
			UnikLink = append(UnikLink, normalizedPair)
			processedPairs[normalizedPair] = true
		}
	}

	return UnikLink
}

// cette partie permet de trier les Room
func CheckRoom(TabContent []string) (tabroom []string, tabroomname []string) {
	var tabverifroom []string
	var found int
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
			if i != 0 {
				if TabContent[i-1] == "##start" || TabContent[i-1] == "##end" {
					continue
				} else {
					tabroom = append(tabroom, TabContent[i])
				}
			} else {
				tabroom = append(tabroom, TabContent[i])
			}
		}
		if len(strings.Split(TabContent[i], " ")) > 3 {
			fmt.Println("ERROR: invalid data format, invalid room detected")
			os.Exit(0)
		}
	}

	for i := range tabroom {
		_, err := strconv.Atoi(strings.Split(tabroom[i], " ")[1])
		_, err2 := strconv.Atoi(strings.Split(tabroom[i], " ")[2])
		if err != nil || err2 != nil {
			fmt.Println("ERROR: invalid data format, invalid room detected")
			os.Exit(0)
		}
		tabverifroom = append(tabverifroom, strings.Split(tabroom[i], " ")[0])
		tabroomname = append(tabroomname, strings.Split(tabroom[i], " ")[0])
	}
	for _, v := range tabroomname {
		found = 0
		for _, w := range tabverifroom {
			if v == w {
				found++
			}
		}
		if found > 1 {
			fmt.Println("ERROR: invalid data format, duplicate room")
			os.Exit(0)
		}
	}

	return tabroom, tabroomname
}

// cette partie efface les commentaire s'il existe
func RemoveComment(content []string) []string {
	var Filtered []string
	for _, v := range content {
		if !strings.Contains(v, "#") || v == "##start" || v == "##end" {
			Filtered = append(Filtered, v)
		}
	}
	return Filtered
}

// cette partie verifie l'existance d'une room
func CheckValidRoom(link []string, room []string) {
	var tlinks []string
	found := false
	for _, val := range link {
		links := strings.Split(val, "-")
		tlinks = append(tlinks, links[0])
		tlinks = append(tlinks, links[1])
	}
	for _, x := range tlinks {
		found = false

		for _, v := range room {
			if v == x {
				found = true
				break
			}
		}
		if !found {
			fmt.Println("ERROR: invalid data format, this room doesn't exist")
			os.Exit(0)
		}
	}
}
