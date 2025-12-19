Hi I am building a text editor using rust


I am using the blog by philipp flenker for this project, will try to implement some features on my own as well:


Learnings :


# Chapter 2:
1. By default terminal is in cooked mode, where input is only sent to the program when the user presses Enter.
2. crossterm is a crate that allows us to interact with the terminal -> we can enter raw mode using this.
3. Normal Mode (Canonical Mode): By default, terminals are in "Canonical mode." This means input is sent to your program only when you press Enter, and typing is echoed (displayed) on the screen automatically.
4. Raw Mode: enable_raw_mode() turns this off. Now, your program reads input byte-by-byte immediately as you type, and nothing is displayed on the screen unless you explicitly print! it.
5. Note on \r: Because you are in Raw Mode, the standard "newline" behavior is disabled. Usually, a newline moves the cursor down and to the left. In Raw Mode, it only moves down. The \r (Carriage Return) forces the cursor back to the start of the line so your output looks neat.
6. In many other programming languages, if a function encounters an error, it will not return, but instead “throw an exception”, which you can catch further above and then try to recover. This means that we effectively have two ways a function can return control to whoever invoked it: Either by returning a value, or by throwing an exception, and both of these things require different pieces of code to handle, making it harder to reason about the code.
7. In Rust, you can return errors from functions just as any other return value, allowing for a much cleaner way to handle exceptional cases. To do this cleanly, Rust has the concept of a Result, which comes in two variants: Ok and Err.
8. Now - what .unwrap() does is, to stay in the metaphor, to assume the box is pink and take the result out of it. If the box is black, your program will stop then and there.

# editor.rs (chapter 3) Making the code idiomatic
1. We define here a new, empty struct, and it's public.
public means that we can access it from elsewhere - i.e. the main.rs. This means we have a way to separate purely internal helper stuff from stuff we want others to know about. Neat!
2. The struct by itself is a bit meaningless up until here. We simply say "A construct exists, and this construct is called Editor", but nothing else. Yet.
3. read(): This function pauses the program (blocks) and waits for an event (like a key press, mouse click, or resize).
4. Char(c): It checks if the key was a character (like 'a', 'b', 'q').
5. if let keyword -> run read(). If it succeeds AND if the result is a Key event, then let me use it. Otherwise, ignore it

# Chapter 4: 
## Editor: 
This component primarily mediates between different UI components, transferring focus and information among them. For now, we only have the full-sized View.
## View: 
This component receives every text-related event from the Editor, such as keypresses for characters, newlines, and so on. The View uses this information to enhance its rendering efficiency and passes modifying events to the Buffer.
## Buffer: 
This component will hold our text. We'll start with a simple representation as plain text and gradually extend it throughout this tutorial to accommodate more data as needed.