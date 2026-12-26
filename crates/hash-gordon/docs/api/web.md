Fetches a page over HTTPS by running `curl`: its body, or `None` when there is no such page.
Only public internet addresses are reached, also after a redirect.

# Errors

When the address is refused, `curl` cannot be run or connect, there are too many redirects, or the
server answers with another status.
