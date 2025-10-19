use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};
use singlestage::*;

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <MetaTags />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/demo.css" />

        // sets the document title
        <Title text="Welcome to Leptos" />

        // content for this welcome page
        <ThemeProvider mode="auto" theme=Theme::Amber>
            <Router>
                <main>
                    <Routes fallback=|| "Page not found.".into_view()>
                        <Route path=StaticSegment("") view=HomePage />
                    </Routes>
                </main>
            </Router>
        </ThemeProvider>
    }
}

/// Renders the home page of your application.
#[component]
fn HomePage() -> impl IntoView {
    // Creates a reactive value to update the button
    let count = RwSignal::new(0.);
    let on_click = move |_| *count.write() += 1.;

    let theme_context = expect_context::<ThemeProviderContext>();
    let theme_mode = RwSignal::new("auto".to_string());

    Effect::new(move || theme_context.mode.set(theme_mode.get().into()));

    view! {
        <h1>"Welcome to Leptos!"</h1>
        <Button on:click=on_click>"Click Me: " {count}</Button>

        <Slider value=count>"Count"</Slider>

        <Separator />

        <RadioGroup value=theme_mode>
            <legend>"Theme Mode"</legend>
            <Radio value="auto">"Auto"</Radio>
            <Radio value="light">"Light"</Radio>
            <Radio value="dark">"Dark"</Radio>
        </RadioGroup>
    }
}
