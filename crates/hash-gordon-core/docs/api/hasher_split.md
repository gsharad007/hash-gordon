Shares the algorithms of a new or running hasher out into at most `parts` hashers, one for each
thread, so that each takes about as long. Feed every part the same bytes and join what they finish.
