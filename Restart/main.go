package main

import (
	"fmt"
	"go-reloaded/functions"
)

func main() {
	texte := "(cap)(up)(low)(cap)(bin)abc(cap)y,cde(up);FGH(low);1E(hex)iunn.zrofizef,zonv!11(bin)?TGJ YHH jBH(cap, 2)"
	result := functions.Execute(texte)
	fmt.Println(result)
}
