use function_example::html;

fn main() {
    let doc = html! {
        <html>
            <body>
                <h1 style="color: red;">"Hello World"</h1>
                <br />
                <p>"here is a simple example of a html macro"</p>
            </body>
        </html>
    };

    println!("{doc:?}");
}
