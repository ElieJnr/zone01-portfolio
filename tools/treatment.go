package tools

import (
	"fmt"
)

func Travel(Paths [][]*Room, Ants []Ant) {
	Travel := []*Parcours{}
	for _, v := range Paths {
		travel := Parcours{
			Chemin: v,
			Ants:   nil,
		}
		Travel = append(Travel, &travel)
	}
	for _, v := range Ants {
		PlaceAntOnShortestPath(Travel, v)
	}
	AttributeTrue(Travel)

	for _, parcours := range Travel {
		for _, namepath := range parcours.Chemin {
			fmt.Print(namepath.ID, " ")
		}
		fmt.Println("")
		for _, ants := range parcours.Ants {
			fmt.Print("ants Name: ", ants.Name, " ")
		}
		fmt.Println("")
	}
	solver := Solver(Travel)
	for i, line := range solver {
		for _, v := range line {
			if v != "" {
				fmt.Print(v)
			}
		}
		if i < len(solver)-1 {
			fmt.Println()
		}
	}
}

func CountStep(Parc Parcours, Fourmi Ant) int {
	return len(Parc.Chemin) + len(Parc.Ants)
}
func AttributeTrue(Travel []*Parcours) {
	i := 0
	for _, parcours := range Travel {
		if len(parcours.Ants) > 0 {
			parcours.Ants[i].Deplacable = true
		}
	}
}

func PlaceAntOnShortestPath(Travel []*Parcours, Ants Ant) {
	shortestPathIndex := -1
	var shortestSteps int

	for i, path := range Travel {
		steps := CountStep(*path, Ants)
		if shortestPathIndex == -1 || steps < shortestSteps {
			shortestPathIndex = i
			shortestSteps = steps
		}
	}

	if shortestPathIndex != -1 {
		Travel[shortestPathIndex].Ants = append(Travel[shortestPathIndex].Ants, &Ants)
	}
}

func Solver(Travel []*Parcours) [][]string {
	i := 1
	tab := [][]string{}
	ok := []string{}
	for !AllReachedEnd(Travel) {
		for _, parcours := range Travel {
			for _, v := range parcours.Ants {
				if v.Position == len(parcours.Chemin) {
					v.IsArrive = true
				}
				if !v.IsArrive {
					if v.Deplacable {
						ok = append(ok, fmt.Sprint(v.Name, "-", parcours.Chemin[v.Position].ID, " "))
						v.Position++
					}
				}

			}

			if i < len(parcours.Ants) {
				parcours.Ants[i].Deplacable = true
			}
		}
		i++
		//fmt.Println()
		tab = append(tab, ok)
		ok = []string{}
	}
	return tab
}

func AllReachedEnd(Travel []*Parcours) bool {
	for _, parcours := range Travel {
		for _, ants := range parcours.Ants {
			if !ants.IsArrive {
				return false
			}
		}
	}
	return true
}
