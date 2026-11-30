SUPPORTED OS : Linux
| File | OS | Architecture |
|-------|-------|--------------------|
| warehouse-manager-linux-x86_64.tar.gz | Linux | x86_64 |

TECH STACK:
- Language : Rust (my beloved ❤️)
- Libraries : Tetra (2D game library)
- IDE : VS Codium (though Hackatime says bash too for some reason?)

SETUP STEPS:
 1. Go to the [release page](https://github.com/solenraxe/warehouse-manager/releases/tag/v0.0.0)
2. Download the .tar.gz (Linux)
3. Double-click on the downloaded file and click "exctract", this will make 2 files, the SDL3 library and the binary.
4. Double-click on the binary to launch the app, everything should work!

A.I. Usage Declaration :
- I had not used A.I. before my 1-2 last commits (before the Text Input and Frontend)
- I used an A.I. generated files called solui_ai.rs as a base for making the Text Input struct work, which is why it appears on Hackatime (and 15 minutes were somehow counted on it?).
- I mostly copy-pasted the frontend once everything else worked (4 U.I. elements put together, nothing grand)
- A.I. time amount to around 30-60 minutes
- I would understand if this time got deducted, I just didn't have enough motivation to finish this and wanted to move on 😭

I mainly just wanted to learn Rust.
I also wanted to replicate one of the projects I'm the most proud of, which is my U.I. python module that works wonderfully using Pygame, but I believe I have failed to do so, as this is not as easy to use.
Making a warehouse manager app is a beginner project I stumbled upon and though it wouldn't be that hard to make, it was more of an excuse to do something rather than a goal itself.
Idk what to say 😭
I'm not especially proud of this project, this might be my worst one yet, but I still want to ship it because in the end, it is my very first project in Rust and I learned a lot about the language while making it.
I also think it's okay to fail sometimes? Failure is as much of an opportunity to learn as success, or so they say.

You can add, remove and view what you have in the warehouse, the buttons and text input are all from the same module I made.
This module handles everything tetra-related, such as the window itself, along with the "context" and the draw & update loops, along with all the sprites the U.I. contains.
Using this module allows me to make other apps in Rust (I won't reuse it this was a failure) by simply copy-pasting the module and describing the U.I. elements and the window in the main file, making app creation faster and more fun.

Here is a screenshot of the finished app:

<img width="400" height="316" alt="image" src="https://github.com/user-attachments/assets/c6daf418-5d12-47fd-a94b-0cc66802aef1" />

And a screenshot of the app before I let A.I. touch it, when it was almost finished:

<img width="400" height="316" alt="image" src="https://github.com/user-attachments/assets/2a098cd0-331d-4cb8-a712-bc82bfbbe66c" />

Have a good day!
