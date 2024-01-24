package tools

import (
	"fmt"
	"os"
	"sort"
)

// cette partie simplifie la création d'une nouvelle pièce en encapsulant la création et l'initialisation d'une instance de Room
func NewRoom(id string) *Room {
	return &Room{
		ID: id,
	}
}

// cette partie crée une connexion bidirectionnelle entre deux pièces en les ajoutant mutuellement à leurs listes de connexions respectives.
func ConnectRooms(room1, room2 *Room) {
	room1.Connections = append(room1.Connections, room2)
	room2.Connections = append(room2.Connections, room1)
}

// cette partie fournit une manière de visualiser les connexions d'une pièce en affichant son identifiant et les identifiants des pièces auxquelles elle est connectée.
func (r *Room) DisplayLink() {
	fmt.Println("========")
	fmt.Println("Room ID: ", r.ID)
	fmt.Println("Connected with: ")
	for _, connection := range r.Connections {
		fmt.Println(connection.ID)
	}
}

// cette partie génère tous les chemins possibles entre deux pièces en utilisant une approche de recherche en profondeur avec backtracking, et les stocke dans la slice paths.
func FindPath(current, destination *Room, usedRooms, visited map[*Room]bool, path []*Room, paths *[][]*Room) {
	visited[current] = true

	path = append(path, current)

	if current == destination {
		*paths = append(*paths, append([]*Room{}, path...))

	} else {
		for _, link := range current.Connections {
			if !visited[link] {
				FindPath(link, destination, usedRooms, visited, path, paths)
			}
		}
	}
	visited[current] = false
}

// cette partie filtre les chemins en éliminant ceux qui ne satisfont pas certaines conditions, en assurant que les pièces sont uniques et enregistrant les pièces utilisées.
func FilterPath2(paths [][]*Room) [][]*Room {
	var uniquePaths [][]*Room
	usedRooms := make(map[*Room]bool)
	for _, path := range paths {
		uniquePath := make([]*Room, 0)
		c := 0
		for _, room := range path {

			if usedRooms[room] && room.ID != path[0].ID && room.ID != path[len(path)-1].ID {
				continue
			} else {
				c++
				uniquePath = append(uniquePath, room)
			}
		}
		if c == len(path) {
			uniquePaths = append(uniquePaths, uniquePath)
			Register(usedRooms, path)
		}
	}

	return uniquePaths
}

// cette partie filtre les chemins en éliminant ceux qui ne satisfont pas certaines conditions, en assurant que les pièces sont uniques et enregistrant les pièces utilisées.
func FilterPath1(paths [][]*Room, start, end *Room) [][]*Room {
	var uniquePaths [][]*Room
	usedRooms := make(map[*Room]bool)
	SortSlice(paths)
	for _, path := range paths {
		uniquePath := make([]*Room, 0)
		c := 0
		for _, room := range path {
			if len(path) == 2 && room.ID == start.ID && room.ID == end.ID {
				uniquePath = append(uniquePath, room)
			}
			if usedRooms[room] && room.ID != path[0].ID && room.ID != path[len(path)-1].ID {
				continue
			} else {
				c++
				uniquePath = append(uniquePath, room)
			}
		}
		if c == len(path) {
			uniquePaths = append(uniquePaths, uniquePath)
			Register(usedRooms, path)
		}
	}
	return uniquePaths
}

// cette partie utilise deux filtres sur une liste de chemins, compare les résultats en fonction de certaines conditions, et retourne la liste filtrée finale.
func FilterPath(paths [][]*Room, start, end *Room) [][]*Room {
	backup := paths
	N := FilterPath2(paths)
	M := FilterPath1(backup, start, end)
	if len(M) == len(N) {
		j := len(M[0])
		o := len(N[0])
		if o > j {
			return M
		}
		return N
	}
	if len(M) > len(N) {
		return M
	}
	return N
}

// cette partie sert à marquer les pièces spécifiées dans la slice tab comme utilisées en les ajoutant à la carte used.
func Register(used map[*Room]bool, tab []*Room) {
	for _, v := range tab {
		used[v] = true
	}
}

// cette partie facilite l'appel à la fonction de recherche en profondeur FindPath en fournissant les paramètres initiaux nécessaires.
func Dfs(Curent, destination *Room, usedRooms map[*Room]bool) [][]*Room {
	var Paths [][]*Room
	visited := make(map[*Room]bool)
	FindPath(Curent, destination, usedRooms, visited, nil, &Paths)
	if len(Paths) < 1 {
		fmt.Println("No exit path found")
		os.Exit(0)
	}
	return Paths
}

// cette partie organise la slice bidimensionnelle tab en triant ses éléments en fonction de la longueur croissante des sous-slices
func SortSlice(tab [][]*Room) {
	sort.Slice(tab, func(i, j int) bool {
		return len(tab[i]) < len(tab[j])
	})
}
