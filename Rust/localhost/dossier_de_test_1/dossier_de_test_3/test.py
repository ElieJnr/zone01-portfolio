#!/usr/bin/env python3


def main():
    print("Content-Type: text/html")  
    print()  

    print("<html><body>")
    print(f"<h1>CGI Script Executed</h1>")
    print(f"<p>Hello from the Common Gateway Interface... </p>")
    print("</body></html>")

if __name__ == "__main__":
    main()
