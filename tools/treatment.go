package tools

import (
	"fmt"
)

//cette partie organise le déplacement des fourmis le long des chemins spécifiés en utilisant plusieurs fonctions auxiliaires.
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

//cette partie calcule et renvoie le nombre total d'étapes dans un parcours en ajoutant la longueur du chemin à la quantité de fourmis présentes dans le parcours.
func CountStep(Parc Parcours, Fourmi Ant) int {
	return len(Parc.Chemin) + len(Parc.Ants)
}

//cette partie attribue la valeur true à la propriété Deplacable de la première fourmi dans chaque parcours qui possède au moins une fourmi.
func AttributeTrue(Travel []*Parcours) {
	i := 0
	for _, parcours := range Travel {
		if len(parcours.Ants) > 0 {
			parcours.Ants[i].Deplacable = true
		}
	}
}

//cette partie place une fourmi sur le chemin le plus court parmi les parcours disponibles en utilisant la fonction CountStep pour évaluer la longueur de chaque chemin.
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

//cette partie résout le problème en déplaçant les fourmis le long de leurs chemins jusqu'à ce qu'elles atteignent leur destination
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

//cette partie vérifie si toutes les fourmis dans tous les parcours ont atteint leur destination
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
