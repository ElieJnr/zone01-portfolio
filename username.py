import requests
from socialscan.util import Platforms, sync_execute_queries

def handle_username(username: str):
    queries = [username]
    platforms = [Platforms.INSTAGRAM, Platforms.GITLAB, Platforms.REDDIT, Platforms.TUMBLR, Platforms.TWITTER]
    results = sync_execute_queries(queries, platforms)
    with open("results.txt", "w") as f:
        for result in results:
            write_result(result, f)

def write_result(result, file):
    if result.link is None:
        file.write(f"{result.platform}: no\n")
    else:
        file.write(f"{result.platform}: yes, link: {result.link}\n")
