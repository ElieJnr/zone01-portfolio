package config

import (
	"ant/tools"
	"fmt"
	"strconv"
	"strings"
)

func Connect(NbrOfAnt int, startroom string, Room []string, endroom string, Links []string) {
	start := tools.NewRoom(startroom)
	end := tools.NewRoom(endroom)
	var tabRoom []*tools.Room
	tabRoom = append(tabRoom, start)
	for _, v := range Room {
		if v != start.ID && v != end.ID {
			tabRoom = append(tabRoom, tools.NewRoom(v))
		}
	}
	tabRoom = append(tabRoom, end)
	for _, v := range tabRoom {
		fmt.Println("Room Id: ", v.ID)
	}
	for _, v := range Links {
		newLink := strings.Split(v, "-")
		for i := 0; i < len(tabRoom); i++ {
			for j := 0; j < len(tabRoom); j++ {
				if tabRoom[i].ID == newLink[0] {
					if tabRoom[j].ID == newLink[1] {
						tools.ConnectRooms(tabRoom[i], tabRoom[j])
					}
				}
			}
		}
	}
	for _, v := range tabRoom {
		fmt.Println("===================")
		fmt.Println("Id: ", v.ID)
		for _, w := range v.Connections {
			fmt.Println(w.ID)
		}
	}
	usedRooms := make(map[*tools.Room]bool)
	paths := tools.Dfs(tabRoom[0], tabRoom[len(tabRoom)-1], usedRooms)
	NewPath := tools.FilterPath(paths,start,end)
	tools.SortSlice(NewPath)
	for _, newPath := range NewPath {
		fmt.Println("TAILLE DU CHEMIN: ", len(newPath))
		for i, room := range newPath {
			fmt.Print(room.ID)
			if i < len(newPath)-1 {
				fmt.Print("->")
			}
		}
		fmt.Println("")
		fmt.Println("=====================")
	}

	var Ants []tools.Ant
	for i := 1; i <= NbrOfAnt; i++ {
		Ant := tools.Ant{
			Name:       "L" + strconv.Itoa(i),
			Deplacable: false,
			Position:   1,
			IsArrive:   false,
		}
		Ants = append(Ants, Ant)
	}

	tools.Travel(NewPath, Ants)
}
