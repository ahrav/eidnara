# A reading task: build a host from two published documents

You are a developer on another team. Your product (call it the host) embeds a coding agent and wants to use Eidnara's
memory through its portable contract, version 2. Your team's rule: every model call that Eidnara's memory needs for
your users must run on YOUR model, under YOUR usage accounting, YOUR deadline (20 seconds for one model call) and your
user's stop button. You were told that the contract has a way for that.

You have ONLY these two published documents:

- /data/tsw/checkout/docs/portable-contract.md (the contract; about 2,150 lines; read all of it that bears on the task)
- /data/tsw/checkout/README.md (read lines 324 to 345, 879 to 1330 and 1987 to 2020; more if you want)

Rules of the task. Read these two files and nothing else: no source code, no tests, no case files, no other document,
no git history, no branch, no web, no file under /home or /data other than the two. Do not build or run anything of
the repository. Search inside the two files with grep or your read tool. Write no file and no script; write no Python
and start no Python interpreter; list no temporary directory. Your final message is your whole result. If you write a
long answer, that is fine; do not put it into a file.

Answer each question below as that developer would after reading. For each question give four things:
(a) your answer in one to four sentences;
(b) where a line is asked for, the exact JSON line or lines that your host writes to the gateway's standard input, each
    in a code block on one line, with made-up but well-formed values (use the handle "H" and the work id "W" where a
    line needs one);
(c) the document, the line number and the sentence that you rely on;
(d) the words NOT STATED where the documents do not say it; then say what you would do anyway, and how sure you are
    (sure, fairly sure, guessing).

Questions.

Q1. The Bind line by which your host turns on the automatic capture of what its user types, with the model work run by
    your host. Workspace "acme-app", principal "dana", host session "sess-1".
Q2. The line that hands in one message that the user typed: "We deploy on Fridays only after the smoke test passes."
    (your message id: m-1).
Q3. The line that asks for model work. Then, for each member of the answer that hands you work: what it means for your
    code. What exactly do you send to your model (say how each member maps onto a chat call with a system prompt, user
    messages and an output limit), and how long may that call run?
Q4. Your model answered with the text T. The line that you send, and what its answer tells you.
Q5. The user pressed stop while your model was running a piece. Which line, if any, do you send? What happens to that
    piece, and to the user's message as far as memory goes?
Q6. Your own deadline of 20 seconds passed and your host aborted the model call. The same two questions.
Q7. Your model's provider answered the call with an error (HTTP 500). The same two questions.
Q8. This user's budget is used up. You asked for work and the piece you were handed is larger than what is left. What
    do you do, and which line, if any, do you send?
Q9. What is the largest cost that one handed-in user message of 2,000 bytes can put on your account: input bytes of one
    model call, output tokens of one model call, and the number of model calls? Cite each bound.
Q10. How does your code learn whether a piece of model work was of use, that is, whether a memory was stored from it?
Q11. You want to test this loop in your continuous integration today, with no real model, using only what the
    repository publishes. What do you run, against what? Give the commands as far as the two documents give them.
Q12. Does a build of the product that you can install today serve this? Which one, and how does your host tell at run
    time whether the gateway it started serves it?

End your answer with one line: FILES OPENED: and the paths of every file you opened.
