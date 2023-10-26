package main

import (
	"fmt"
	"groupie/internals/handlers"
	"net/http"
)

type routes struct {
	path    string
	handler http.HandlerFunc
}

var Routes = []routes{
	{"/", handlers.HomePage},
	{"/info-page", handlers.BasePage},
}

const port = ":8080"

func main() {
	fs := http.FileServer(http.Dir("./static"))
	http.Handle("/static/", http.StripPrefix("/static/", fs))

	for _, route := range Routes {
		http.Handle(route.path, handlers.Middleware(route.handler))
	}

	fmt.Println("http://localhost" + port)
	http.ListenAndServe(port, nil)
}

// ################################ ElieJnr ###############################

// ################################ K3Nd! #######################################

// ############################### Murielle #################################
