```markdown
# Tutorial WebServer (Student should do it and submit it)

This tutorial is based on Chapter 20 of The Rust Programming Language book. See this URL for more detail: [https://rust-book.cs.brown.edu/ch20-00-final-project-a-web-server.html](https://rust-book.cs.brown.edu/ch20-00-final-project-a-web-server.html).

Students should re-do it, make a commit, push to the repository, add reflection notes as part of Readme.md in his/her repository, give access to the teaching assistant and submit the repository to SCELE.

## Tutorial: Web Server

We well review some parts of the tutorial in class. We will build our own web server. It is just a simple one. To show how Rust is in action. For a better and production ready web server you may consider Rocket.

We will do:
1. Listen for TCP connections on a socket.
2. Parse a small number of HTTP requests.
3. Create a proper HTTP response.
4. Improve the throughput of our server with a thread pool.

In the course of "Pemrograman Berbasis Platform" you already create a web app, using standard web server frameworks such as Django. It is a complete system, where it consists of the library, template engine, migration, ORM, and the web-server and others.

Now, we would like to create a simple web-server program. First, students can do in their machine:

```bash
$ cargo new hello
Created binary (application) 'hello' project
$ cd hello
```

It will create a directory and it already initiates as a git repository. You can try to push to your git repository on the server, but before that, you need to set the URL of your repository that should already be initialized previously.

```bash
$ git push
fatal: No configured push destination.
Either specify the URL from the command-line or configure a remote repository using

git remote add <name> <url>

and then push using the remote name

git push <name>
```

---

This part of information can just be ignored for students who are already familiar with git and able to solve the problem in the previous screen. If I decide to follow this quick guide I will use gitlab.cs.ui.ac.id it can also be gitlab.com or github.com.

For example, previously I already initiated a blank repository in the [https://gitlab.cs.ui.ac.id](https://gitlab.cs.ui.ac.id).

After I get the repository url, such as: `https://gitlab.cs.ui.ac.id/ade/advprog-modul6.git`

I do this in my machine: (you should use your own repository, and work on your directory)

```bash
git remote add tutorial6 [https://gitlab.cs.ui.ac.id/ade/advprog-modul6.git](https://gitlab.cs.ui.ac.id/ade/advprog-modul6.git)
git add .
git commit -m "initialized"
[master (root-commit) 03ebc47] initialized
3 files changed, 12 insertions(+)
create mode 100644 .gitignore
create mode 100644 Cargo.toml
create mode 100644 src/main.rs

git push tutorial6
Username for '[https://gitlab.cs.ui.ac.id](https://gitlab.cs.ui.ac.id)': ade
Password for '[https://ade@gitlab.cs.ui.ac.id](https://ade@gitlab.cs.ui.ac.id)':
Enumerating objects: 6, done.
Counting objects: 100% (6/6), done.
Compressing objects: 100% (3/3), done.
Writing objects: 100% (6/6), 526 bytes | 526.00 KiB/s, done.
Total 6 (delta 0), reused (delta 0), pack-reused 0
To [https://gitlab.cs.ui.ac.id/ade/advprog-modul6.git](https://gitlab.cs.ui.ac.id/ade/advprog-modul6.git)
* [new branch] master -> master
```

This basically can be applied with any git repository, either gitlab.com or github.com, choose your favorite one. Don't forget to give access to your teaching assistant just as the previous tutorial. If you choose to name it as example: tutorial6, make sure everyone you want to push, you do: `git push tutorial6`.

That is a brief information about git. Let's continue with the tutorial.

---

## Milestone 1: Single threaded web server

### Listening to TCP connection

**Filename: src/main.rs**

```rust
use std::net::TcpListener;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();

    for stream in listener.incoming() {
        let stream = stream.unwrap();

        println!("Connection established!");
    }
}
```

Here is the code, you can copy paste this code into the mentioned files. You can replace the old version of the files. Now you can try run using your ide, or type in your console: `cargo run`

And then form your browser, you try to access the following URL: `http://127.0.0.1:7878`

You browser would not show anything because we have write much code, but If you have access to your console, we can see something like this:

```bash
cargo run
   Compiling hello v0.1.0 (/Users/adeazurat/Workspaces/AdvProg/tutorial/hello)
warning: unused variable: `stream`
 --> src/main.rs:7:13
  |
7 |         let stream = stream.unwrap();
  |             ^^^^^^ help: if this is intentional, prefix it with an underscore: `_stream`
  |
  = note: `#[warn(unused_variables)]` on by default

warning: `hello` (bin "hello") generated 1 warning (run `cargo fix --bin "hello"` to apply 1 suggestion)
    Finished dev [unoptimized + debuginfo] target(s) in 0.78s
     Running `/Users/adeazurat/Workspaces/AdvProg/tutorial/hello/target/debug/hello`
Connection established!
Connection established!
Connection established!
```

This show that the program already listening to browser request. If you see several messages of "Connection established!" it possibly because your browser attempted to re-try the request when it didn't get anything. It is a normal behavior of a browser.

Let's continue. You may want to stop you server program by typing ctrl-c in the console or if you run an IDE, choose to stop it or kill it. (check you IDE guidance). If you don't do it, you may failed to run it the second time because the port 7878 is still being you by your previous still running program.

---

We would like to handle the request from the browser, but first we need to know how they communicate.

**What is a request from the browser?**

Try to update your program with this one:

**Filename: src/main.rs**

```rust
use std::{
    io::{prelude::*, BufReader},
    net::{TcpListener, TcpStream},
};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();

    for stream in listener.incoming() {
        let stream = stream.unwrap();

        handle_connection(stream);
    }
}

fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&mut stream);
    let http_request: Vec<_> = buf_reader
        .lines()
        .map(|result| result.unwrap())
        .take_while(|line| !line.is_empty())
        .collect();

    println!("Request: {:#?}", http_request);
}
```

Here we add method name `handle_connection`. This method should handle how the server will behave when it receives a connection request from a browser.

Run again your program, and then try to access it again from your browser `http://127.0.0.1:7878` :

```bash
cargo run
   Compiling hello v0.1.0 (/Users/adeazurat/Workspaces/AdvProg/tutorial/hello)
    Finished dev [unoptimized + debuginfo] target(s) in 1.14s
     Running `/Users/adeazurat/Workspaces/AdvProg/tutorial/hello/target/debug/hello`
Request: [
    "GET / HTTP/1.1",
    "Host: 127.0.0.1:7878",
    "Upgrade-Insecure-Requests: 1",
    "Accept: text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
    "User-Agent: Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/16.1 Safari/605.1.15",
    "Accept-Language: en-US,en;q=0.9",
    "Accept-Encoding: gzip, deflate",
    "Connection: keep-alive",
]
```

This is an example of my machine. Yours will be different.

You may need to check the Rust documentation to understand what is inside the `handle_connection` method. Write as reflection notes in the Readme.md. Write it nicely.

** (1) [Commit]** Add reflection notes in Readme.md, put the title clearly such as Commit 1 Reflection notes. commit your works, put commit message **"(1) Handle-connection, check response"**, and then push it to your repository.

---

## Milestone 2: Returning HTML

We still don't have anything in our browser. We would like to have something. Let's modify the `handle_connection` method so it can show a simple html page that can be rendered by the browser.

**Filename: src/main.rs**

```rust
use std::{
    fs,
    io::{prelude::*, BufReader},
    net::{TcpListener, TcpStream},
};

// --snip--

fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&mut stream);
    let http_request: Vec<_> = buf_reader
        .lines()
        .map(|result| result.unwrap())
        .take_while(|line| !line.is_empty())
        .collect();

    let status_line = "HTTP/1.1 200 OK";
    let contents = fs::read_to_string("hello.html").unwrap();
    let length = contents.len();

    let response = format!(
        "{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}"
    );

    stream.write_all(response.as_bytes()).unwrap();
}
```

**Filename: hello.html**

```html
<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="utf-8">
    <title>Hello!</title>
  </head>
  <body>
    <h1>Hello!</h1>
    <p>Hi from Rust, running from ade's machine.</p>
  </body>
</html>
```

When you type `cargo run`, make sure you are in the same directory as the location of the `hello.html`.

You may need to read more regarding some of text that your program should write to the browser such "Content-Length" and others, check the chapter 20 or other resources on that. Write your own reflection of what you have learned about the new code the `handle_connection`.

When you run it (make sure you already killed the previous program), you may have something like this. But this is from my machine. You may need to edit the `hello.html` to write your own message.

Capture your screen, put it as file such as `commit2.png` and put it also the your Readme.md. You can find some guidance to put image into the markdown file of your Readme.md you can do something like this in your readme:

`![Commit 2 screen capture](/assets/images/commit2.png)`

** (2) [Commit]** Complete your reflection on the new `handle_connection` in the readme.md, put the title clearly such as Commit 2 Reflection notes. commit with message **"(2) Returning HTML"**, push it to your git repository server.

---

## Milestone 3: Validating request and selectively responding

Now, our server will always return the `hello.html` no matter what. When you surf internet, sometime the server give respond that a page is not available. We would like to create a simple thing of that part. Just give a correct page and not available page, for the simplicity of this tutorial.

Keep in mind, that a production ready web-server has more capability. Follow the instruction in Chapter 20, part: **Validating the Request and Selectively Responding**

Now, if you ask for `http://127.0.0.1:7878/bad` in your browser, it give you something like this. You better do up to the refactoring one, and you need to explain in your reflection notes, how to split between response and why the refactoring is needed. You also need to capture your own screen shot, with your own message.

** (3) [Commit]** Add additional reflection notes, put the title clearly such as Commit 3 Reflection notes. Commit your work with message **"(3) Validating request and selectively responding"**. Push your commit.

---

## Milestone 4: Simulation slow response

Our server is running on single thread. This is not good. Let simulate it to see the problem. Let add this code to your previous program:

```rust
use std::{
    fs,
    io::{prelude::*, BufReader},
    net::{TcpListener, TcpStream},
    thread,
    time::Duration,
};

// --snip--

fn handle_connection(mut stream: TcpStream) {
    // --snip--

    let (status_line, filename) = match &request_line[..] {
        "GET / HTTP/1.1" => ("HTTP/1.1 200 OK", "hello.html"),
        "GET /sleep HTTP/1.1" => {
            thread::sleep(Duration::from_secs(10));
            ("HTTP/1.1 200 OK", "hello.html")
        }
        _ => ("HTTP/1.1 404 NOT FOUND", "404.html"),
    };

    // --snip--
}
```

Let's open two of browser windows, try `127.0.0.1/sleep` in one of them, and try in other windows `127.0.0.1`. Pay attention that the browser take some time to load. You can imagine if many users try to access it. See how it works and try to understand why it works like that.

** (4) [Commit]** Add additional reflection notes, put the title clearly such as Commit 4 Reflection notes. Commit your work with message **"(4) Simulation of slow request."**

---

## Milestone 5: Multithreaded Server

Now we are motivated to improve our server. You can follow detail instruction from the book:
[https://rust-book.cs.brown.edu/ch20-02-multithreaded.html](https://rust-book.cs.brown.edu/ch20-02-multithreaded.html)

Try to understand how the ThreadPool works.

** (5) [Commit]** Add additional reflection notes, put the title clearly such as Commit 5 Reflection notes. Commit your work with message **"(5) Multithreaded server using Threadpool"**

**Bonus:** Try to create a function build as a replacement for new and compare.

** (Bonus) [Commit]** Add additional reflection notes, put the title clearly such as Commit Bonus Reflection notes. Commit your work with message **"(Bonus) Function improvement"**

---

## Grading Scheme Tutorial 6

### Scale
* Students should follow the instructions in the given module.
* Do the tutorial in the module.
* Make sure to do all the commits as requested.
* Do not squash your commit during the merge process. It may destroy your commits history and the teaching assistants cannot evaluate it.
* Write down your personal reflection notes as markdown in the readme.md on your master branch.
* Push your work to the repository.
* Give access to the teaching assistants.
* Submit the repository in the scele.

All components will be scored on discrete scale 0,1,2,3,4. Grade 4 is the highest grade, equivalent to A. No Partial score Score 0 is for not submitting.

### Components
* 40% - Commits
* 40% - Reflection
* 20% - Correctness
* Bonus 10%: Reflection (5%) and Correctness (5%).

### Rubrics Utama - 100%

| Component | Score 4 | Score 3 | Score 2 | Score 1 |
| :--- | :--- | :--- | :--- | :--- |
| **Correctness** | Correct perfectly as requested. | Something is missing. Or only do the tutorial parts. Exercise is missing. | A lot of requirements are missing, but the program still runs. | Incorrect program. |
| **Reflection (for each reflection)** | More than 5 sentences. The description is sound. | Less than or equal 5 sentences. The description is sound. | The description is not sound although still related. | The description is not sound. It is not related to the topics. |
| **Commit (evaluated on all commits)** | Commit correctly | Commit is not correct. | Commit correctly but late | Incorrect commit |```