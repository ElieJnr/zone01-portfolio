#!/usr/bin/env python3
import sys
import os

def main():
    # Read the environment variables (CGI expects them to be set)
    content_type = os.environ.get("CONTENT_TYPE", "")
    content_length = os.environ.get("CONTENT_LENGTH", "0")
    path_info = os.environ.get("PATH_INFO", "")
    method = os.environ.get("REQUEST_METHOD", "GET")
    
    # Print the HTTP headers (CGI expects this format)
    print("Content-Type: text/html")  # Content-Type header
    print()  # Blank line to separate headers from body
    
    # Read the request body (if POST or PUT)
    if method in ["POST", "PUT"]:
        body = sys.stdin.read()  # Read the entire body from stdin
        print(f"Received body: {body}")  # Log or print the body (for debugging)

    # Start printing the HTML content
    print("<html><body>")
    print(f"<h1>CGI Script Executed</h1>")
    print(f"<p>Request Method: {method}</p>")
    print(f"<p>Path Info: {path_info}</p>")
    print(f"<p>Content-Type: {content_type}</p>")
    print(f"<p>Content-Length: {content_length}</p>")
    
    if method in ["POST", "PUT"]:
        print(f"<p>Received Body: {body}</p>")
    
    print("</body></html>")

if __name__ == "__main__":
    main()
