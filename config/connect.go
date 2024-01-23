package config

import (
	"ant/tools"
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
	usedRooms := make(map[*tools.Room]bool)
	paths := tools.Dfs(tabRoom[0], tabRoom[len(tabRoom)-1], usedRooms)
	NewPath := tools.FilterPath(paths, start, end)
	tools.SortSlice(NewPath)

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
