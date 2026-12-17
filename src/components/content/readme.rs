use crate::routes::Route;
use yew::{function_component, html, Html};
use yew_router::prelude::Link;

#[function_component(ProjectList)]
pub fn project_list() -> Html {
    html! {
            <section class="library-section">

                <div class="section-heading">
                    <p class="eyebrow">{"Library"}</p>
                    <h2>{"Projects"}</h2>
                </div>

                <div class="project-table">

                    <Link<Route> classes="project-row" to={Route::Project { name: "campus".to_string() }}>
                        <span class="project-name">{"Campus"}</span>
                        <span>{"Student networking and study app"}</span>
                        <span class="tech-badges">
                            <span class="tech-badge">{".NET"}</span>
                            <span class="tech-badge">{"PostgreSQL"}</span>
                            <span class="tech-badge">{"RabbitMQ"}</span>
                            <span class="tech-badge">{"SignalR"}</span>
                        </span>
    <span class="project-arrow" aria-hidden="true">{"→"}</span>
                    </Link<Route>>

                    <Link<Route> classes="project-row" to={Route::Project { name: "floating_point_unit".to_string() }}>
                        <span class="project-name">{"Floating Point Unit"}</span>
                        <span>{"IEEE 754 floating-point arithmetic unit"}</span>
                        <span class="tech-badges">
                            <span class="tech-badge">{"SystemVerilog"}</span>
                            <span class="tech-badge">{"Rust"}</span>
                        </span>
    <span class="project-arrow" aria-hidden="true">{"→"}</span>
                    </Link<Route>>

                    <Link<Route> classes="project-row" to={Route::Project { name: "vortexnote".to_string() }}>
                        <span class="project-name">{"Vortex Platform"}</span>
                        <span>{"File management platform with AI-powered document search"}</span>
                        <span class="tech-badges">
                            <span class="tech-badge">{"Rust"}</span>
                            <span class="tech-badge">{"Go"}</span>
                            <span class="tech-badge">{"Python"}</span>
                            <span class="tech-badge">{"Svelte"}</span>
                        </span>
    <span class="project-arrow" aria-hidden="true">{"→"}</span>
                    </Link<Route>>

                    <Link<Route> classes="project-row" to={Route::Project { name: "llm_debate".to_string() }}>
                        <span class="project-name">{"LLM Debate"}</span>
                        <span>{"Multi-agent debate system for better reasoning"}</span>
                        <span class="tech-badges">
                            <span class="tech-badge">{"Python"}</span>
                            <span class="tech-badge">{"Multi-agent"}</span>
                        </span>
    <span class="project-arrow" aria-hidden="true">{"→"}</span>
                    </Link<Route>>

                    <Link<Route> classes="project-row" to={Route::Project { name: "ragtrace".to_string() }}>
                        <span class="project-name">{"RAGTrace"}</span>
                        <span>{"Different RAG approach analysis visualization and diagnostics"}</span>
                        <span class="tech-badges">
                            <span class="tech-badge">{"Python"}</span>
                            <span class="tech-badge">{"RAG"}</span>
                        </span>
    <span class="project-arrow" aria-hidden="true">{"→"}</span>
                    </Link<Route>>

                    <Link<Route> classes="project-row" to={Route::Project { name: "watchclean".to_string() }}>
                        <span class="project-name">{"watchclean.tv"}</span>
                        <span>{"Local media collection manager"}</span>
                        <span class="tech-badges">
                            <span class="tech-badge">{"Go"}</span>
                        </span>
    <span class="project-arrow" aria-hidden="true">{"→"}</span>
                    </Link<Route>>

                    <Link<Route> classes="project-row" to={Route::Project { name: "only_vim".to_string() }}>
                        <span class="project-name">{"OnlyVim"}</span>
                        <span>{"Minimal Neovim distribution"}</span>
                        <span class="tech-badges">
                            <span class="tech-badge">{"Lua"}</span>
                            <span class="tech-badge">{"Neovim"}</span>
                        </span>
    <span class="project-arrow" aria-hidden="true">{"→"}</span>
                    </Link<Route>>

                </div>
            </section>
    }
}

#[function_component(Readme)]
pub fn readme() -> Html {
    html! {
        <div class="readme-container">

            <section class="hero">
                <h2>{"Hi, I'm Mate Kopaliani"}</h2>
                <p class="hero-copy">
                    {"Computer Science graduate and software engineer building back-end systems with AI integration, \
                    such as RAG and agents. I also enjoy terminal-centered workflows, system design experiments and low-level work."}
                </p>
                <div class="hero-actions">
                    <a class="button-secondary" href="https://github.com/Ka10ken1" target="_blank">{"GitHub"}</a>
                    <a class="button-secondary" href="https://www.linkedin.com/in/mate-kopaliani-8838a7277" target="_blank">{"LinkedIn"}</a>
                    <a class="button-secondary" href="mailto:matekopaliani12@gmail.com">{"Email"}</a>
                </div>
            </section>

            <section class="resume-section" aria-label="Background">
                <div class="section-heading">
                    <h2>{"Experience"}</h2>
                </div>

                <div class="resume-list">
                    <article class="resume-entry">
                        <div class="resume-entry__meta">
                            <span class="resume-entry__title">{"Software Engineer"}</span>
                            <span class="resume-entry__org">
                                <a href="https://www.cvcertified.com/" target="_blank" rel="noopener noreferrer">{"Collision Vision"}</a>
                                {" · Aug 2025 – Present"}
                            </span>
                        </div>
                        <p class="resume-entry__summary">
                            {"Building back-end services for an automotive certification platform in .NET. I also develop its live AI chatbot, \
                            largely on my own, which guides users through the site, answers questions about tools and performs actions such as scheduling."}
                        </p>
                    </article>

                    <article class="resume-entry">
                        <div class="resume-entry__meta">
                            <span class="resume-entry__title">{"Back-end Engineering Intern"}</span>
                            <span class="resume-entry__org">
                                <a href="https://api24.ge" target="_blank" rel="noopener noreferrer">{"api24.ge"}</a>
                                {" · Mar 2025 – Aug 2025"}
                            </span>
                        </div>
                        <p class="resume-entry__summary">
                            {"Built systems around OCR, document processing, and translation workflows."}
                        </p>
                    </article>

                    <article class="resume-entry">
                        <div class="resume-entry__meta">
                            <span class="resume-entry__title">{"Linear Algebra Student Tutor"}</span>
                            <span class="resume-entry__org">
                                <a href="https://kiu.edu.ge" target="_blank" rel="noopener noreferrer">{"Kutaisi International University"}</a>
                                {" · Sep 2024 – Jan 2025"}
                            </span>
                        </div>
                        <p class="resume-entry__summary">
                            {"Held weekly meetings with peer students, reviewed previous-week material, and helped reinforce core linear algebra topics."}
                        </p>
                    </article>
                </div>
            </section>

            <ProjectList />

            <section class="resume-section" aria-label="Education">
                <div class="section-heading">
                    <h2>{"Education"}</h2>
                </div>

                <div class="resume-list">
                    <article class="resume-entry">
                        <div class="resume-entry__meta">
                            <span class="resume-entry__title">{"B.S. in Computer Science, Minor in Mathematics"}</span>
                            <span class="resume-entry__org">
                                <a href="https://kiu.edu.ge" target="_blank" rel="noopener noreferrer">{"Kutaisi International University"}</a>
                            </span>
                        </div>
                        <p class="resume-entry__summary">
                            {"Graduated with a 3.6/4.0 GPA and an average score of 93/100."}
                        </p>
                    </article>
                </div>
            </section>

            <section class="resume-section" aria-label="Bachelor Thesis">
                <div class="section-heading">
                    <h2>{"Bachelor Thesis"}</h2>
                </div>

                <div class="resume-list">
                    <article class="resume-entry">
                        <div class="resume-entry__meta">
                            <span class="resume-entry__title">{"Floating Point Unit"}</span>
                            <span class="resume-entry__org">{"Rated 99/100"}</span>
                        </div>
                        <p class="resume-entry__summary">
                            {"Bachelor thesis, co-authored with Zura Kajaia, focused on designing and implementing an IEEE 754 floating-point arithmetic unit. Supervisors: "}
                            <a
                                href="https://research.com/u/wolfgang-j-paul"
                                target="_blank"
                                rel="noopener noreferrer"
                            >
                                {"Wolfgang J. Paul"}
                            </a>
                            {" and "}
                            <a
                                href="https://www.linkedin.com/in/waltertichy/"
                                target="_blank"
                                rel="noopener noreferrer"
                            >
                                {"Walter Tichy"}
                            </a>
                            {"."}
                        </p>
                        <div class="quick-links">
                            <a href="/hosting/thesis.pdf" download="thesis.pdf">{"Download thesis"}</a>
                        </div>
                    </article>
                </div>
            </section>
        </div>
    }
}
