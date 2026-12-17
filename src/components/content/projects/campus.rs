use crate::components::content::projects::project_page::ProjectPage;
use yew::{Html, function_component, html};

#[function_component(Campus)]
pub fn campus() -> Html
{
    html!
    {
        <ProjectPage
            title="Campus"
            tagline="Student networking and study app"
            description="A backend that helps university students find people who study the same thing, then study with them. Students verify their university email, discover others by field, degree level, distance, interests and skills, chat in real time, and plan study sessions."
            tools={vec![
                ".NET 10".to_string(),
                "PostgreSQL/PostGIS".to_string(),
                "RabbitMQ".to_string(),
                "SignalR".to_string(),
                "Hangfire".to_string(),
                "Docker".to_string(),
                "OpenTelemetry".to_string(),
            ]}
            features={vec![
                "Google sign-in with rotating refresh tokens and university email verification".to_string(),
                "Student discovery with ranking and a map view".to_string(),
                "Direct and group chat with attachments and reactions".to_string(),
                "Study plans, practice questions, study sessions and reminders".to_string(),
                "Transactional outbox for reliable background emails and push notifications".to_string(),
                "Per-tier feature limits and quotas".to_string(),
            ]}
            github_url="https://github.com/Ka10ken1/campus-api"
        />
    }
}
