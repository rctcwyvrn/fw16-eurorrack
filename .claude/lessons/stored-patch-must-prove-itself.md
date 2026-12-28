Anything the card loads by itself at the start must first have proved that it runs, because nobody can reach the Daisy's buttons inside the laptop.

- A stored patch that panics or overloads the processor would come back at every start, and reinstalling the program does not erase it.
- So `keeper.rs` stores a patch only after 5 seconds of playing, and `main.rs` skips the stored patch if the memory chip failed its test.
- `Flash::write` of daisy-embassy 0.3.0 erases every sector it touches by itself. A write that starts inside a sector destroys what lies before it.
