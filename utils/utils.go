package utils

import (
	"bufio"
	"fmt"
	"lem-in/functions"
	"os"
	"strconv"
	"strings"
)

func Format(filename string) {
	content, err := ReadLines(filename)
	if err != nil || len(content) == 0 {
		fmt.Println("ERROR: invalid data format, ", err)
		return
	}
	if !IsValid(content) {
		return
	}

	str := functions.RemoveComment(content)

	NumberOfAnt := functions.CheckNbrAnt(str)
	Start, StartRoom := functions.CheckStartRoom(str)
	End, EndRoom := functions.CheckEndRoom(str)
	Room, RoomName := functions.CheckRoom(str)
	Links := functions.Checklink(str)
	functions.CheckValidRoom(Links, RoomName)
	// nbr de fourmis
	fmt.Println(NumberOfAnt)
	fmt.Println(Start)
	// room
	fmt.Println(Room)
	fmt.Println(End)
	// lien
	fmt.Println(Links)
	// entre
	fmt.Println("start room", StartRoom)
	// sortie
	fmt.Println("end room", EndRoom)
	// nom de chaque room
	fmt.Println("Room Name", RoomName)
	fmt.Println("Affichage normal")
	contents := Reformat(NumberOfAnt, Start, End, Room, Links)
	for _, v := range contents {
		fmt.Println(v)
	}
}

// verifie si le fichier ne commence pas par # ou l verirfie s'il y'a pas de duplication de start et end et s'il n'y a pas espaces
func IsValid(content []string) bool {
	for i, contentStr := range content {
		if i == 0 && (strings.ToLower(contentStr) == "l" || contentStr == "#") {
			fmt.Println("ERROR: invalid data format, The file must not start with L or #")
			return false
		}

		for _, v := range content {
			if v == " " || v == "" {
				fmt.Println("ERROR: invalid data format, The file must no Spaces")
				return false
			}
		}

		foundStart := strings.Count(strings.Join(content, ""), "##start")
		foundEnd := strings.Count(strings.Join(content, ""), "##end")
		if foundStart != 1 || foundEnd != 1 {
			fmt.Println("ERROR: invalid data format, The file must contain a ##start and a ##end")
			return false
		}
	}

	return true
}

// lis le fichier ligne par ligne
func ReadLines(filename string) ([]string, error) {
	file, err := os.Open(filename)
	if err != nil {
		return nil, err
	}
	defer file.Close()

	var lines []string
	scanner := bufio.NewScanner(file)
	for scanner.Scan() {
		lines = append(lines, scanner.Text())
	}
	for i, v := range lines {
		lines[i] = strings.TrimSpace(v)
	}
	return lines, scanner.Err()
}

// cette partie gere l'affichage du fichier
func Reformat(numberOfAnt int, startRoom, endRoom, room, links []string) []string {
	var FinalTab []string

	FinalTab = append(FinalTab, strconv.Itoa(numberOfAnt))
	FinalTab = append(FinalTab, startRoom...)
	FinalTab = append(FinalTab, room...)
	FinalTab = append(FinalTab, endRoom...)
	FinalTab = append(FinalTab, links...)

	return FinalTab
}
