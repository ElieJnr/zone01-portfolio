package main

import (
	"fmt"
	"groupie/internals/handlers"
	"net/http"
	"os"
)

type routes struct {
	path    string
	handler http.HandlerFunc
}

var Routes = []routes{
	{"/", handlers.HomePage},
	{"/info-page", handlers.BasePage},
	{"/searchpage", handlers.SearchPage},
}

const port = ":8080"

func main() {
	if len(os.Args) == 1 {

		fs := http.FileServer(http.Dir("./static"))
		http.Handle("/static/", http.StripPrefix("/static/", fs))

		for _, route := range Routes {
			http.Handle(route.path, handlers.Middleware(route.handler))
		}

		fmt.Println("http://localhost" + port)
		http.ListenAndServe(port, nil)
	} else {
		fmt.Println("Usage: go run .")
	}
}

// ################################ ElieJnr ###############################

// ################################ K3Nd! #######################################

// ############################### Murielle #################################
