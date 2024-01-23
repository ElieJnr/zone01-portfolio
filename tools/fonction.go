package tools

import (
	"fmt"
	"os"
	"os/exec"
	"sort"
)

func NewRoom(id string) *Room {
	return &Room{
		ID: id,
	}
}

func ConnectRooms(room1, room2 *Room) {
	room1.Connections = append(room1.Connections, room2)
	room2.Connections = append(room2.Connections, room1)
}

func (r *Room) DisplayLink() {
	fmt.Println("========")
	fmt.Println("Room ID: ", r.ID)
	fmt.Println("Connected with: ")
	for _, connection := range r.Connections {
		fmt.Println(connection.ID)
	}
}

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

func FilterPath1(paths [][]*Room,start,end *Room) [][]*Room {
	var uniquePaths [][]*Room
	usedRooms := make(map[*Room]bool)
	SortSlice(paths)
	for _, path := range paths {
		uniquePath := make([]*Room, 0)
		c := 0
		for _, room := range path {
			if len(path)== 2 && room.ID == start.ID && room.ID == end.ID {
				uniquePath = append(uniquePath, room)
			}
			if usedRooms[room]  && room.ID != path[0].ID && room.ID != path[len(path)-1].ID {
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

func FilterPath(paths [][]*Room,start,end *Room) [][]*Room {
	backup := paths
	N := FilterPath2(paths)
	M := FilterPath1(backup,start,end)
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



func Register(used map[*Room]bool, tab []*Room) {
	for _, v := range tab {
		used[v] = true
	}
}

func Dfs(Curent, destination *Room, usedRooms map[*Room]bool) [][]*Room {
	var Paths [][]*Room
	visited := make(map[*Room]bool)
	FindPath(Curent, destination, usedRooms, visited, nil, &Paths)
	return Paths
}


func SortSlice(tab [][]*Room) {
	sort.Slice(tab, func(i, j int) bool {
		return len(tab[i]) < len(tab[j])
	})
}

func Clear() {
	cmd := exec.Command("clear")
	cmd.Stdout = os.Stdout
	cmd.Run()
}
