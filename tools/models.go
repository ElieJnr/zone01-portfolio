package tools

type Parcours struct {
	Chemin []*Room
	Ants   []*Ant
}

type Room struct {
	ID          string
	Connections []*Room
}

type Ant struct {
	Name       string
	Deplacable bool
	Position   int
	IsArrive   bool
}

