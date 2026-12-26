// Fictional sample. Replace all details and links before applying.
#set page(paper: "a4", margin: 12mm)
#set text(font: "Libertinus Serif", size: 11pt, lang: "en")
#set par(leading: 0.62em, spacing: 0.55em)
#set list(tight: false, indent: 0.35em, body-indent: 0.65em, spacing: 0.42em)
#show link: underline
#show heading.where(level: 1): it => block(above: 16pt, below: 8pt, inset: (bottom: 3pt), stroke: (bottom: 0.6pt), width: 100%)[
  #text(size: 12pt, weight: "bold", upper(it.body))
]

#let education(university, dates, degree, grade, thesis, modules) = [
  *#university* #h(1fr) #dates \
  #emph(degree) \
  #grade
  - *Master’s thesis:* #thesis
  - *Relevant modules:* #modules
]

#let role(title, dates, employer, location, summary, achievements) = [
  *#title* #h(1fr) #dates \
  #emph(employer) #h(1fr) #location \
  #summary
  #achievements
]

#let project(name, repo, stack, summary, achievements) = [
  *#name* #h(1fr) #link("https://github.com/" + repo)[github.com/#repo] \
  #emph(stack) \
  #summary
  #achievements
]

#text(size: 24pt, weight: "bold")[Alex Morgan] \
#link("https://www.linkedin.com/in/alex-morgan-example")[linkedin.com/in/alex-morgan-example] |
#link("https://github.com/alex-example")[github.com/alex-example] |
#link("mailto:alex.morgan@example.com")[alex.morgan\@example.com]

= Education
#education(
  [University of Bristol], [Sep 2020 – Jun 2024],
  [MSci Mathematics],
  [Upper Second-Class Honours (2:1) overall, 78% in the master’s year.],
  [Compared three methods for forecasting rail delays using two years of arrival data.],
  [Stochastic Processes, Numerical Analysis, Statistical Computing, Graph Theory.]
)

= Work Experience
#role(
  [Software Engineer], [Jul 2024 – Present],
  [Northbank Logistics], [London, UK],
  [Build routing and tracking tools for dispatchers managing 12,000 deliveries a day.]
)[
  - Cut route planning time from 18 minutes to 6 by caching travel times between frequently visited stops.
  - Added duplicate detection to the tracking service, preventing repeat alerts when drivers lost mobile coverage.
  - Wrote a replay tool that let engineers reproduce delivery failures locally using anonymised event logs.
  - Worked with six dispatchers to redesign the late deliveries report, saving each team 30 minutes per shift.
]

#v(8pt)
#role(
  [Data Analyst Intern], [Jun 2023 – Sep 2023],
  [Avon Cycle Hire], [Bristol, UK],
  [Analysed trip records to help operations staff decide where to move bikes before the morning commute.]
)[
  - Matched 1.2 million trip records to hourly weather observations using Python and SQL.
  - Identified eight stations that routinely ran out of bikes before 9 am and proposed revised overnight allocations.
  - Automated weekly demand reports, reducing preparation time from two hours to ten minutes.
]

= Projects
#project(
  [Rail Delay Explorer], "alex-example/rail-delay",
  [Rust, Axum, SQLite, JavaScript],
  [Built a web app that compares journey times by departure hour across 40 commuter routes.]
)[
  - Streamed timetable records into SQLite to process a 3 GB dataset with less than 150 MB of memory.
  - Reduced median query time from 420 ms to 35 ms by indexing station pairs and departure times.
  - Added tests for overnight journeys, cancelled services and daylight saving changes.
]

#v(8pt)
#project(
  [Shift Planner], "alex-example/shift-planner",
  [Python, SciPy, React],
  [Created a scheduling tool that assigns volunteers to shifts based on availability and staffing needs.]
)[
  - Modelled shift coverage and maximum weekly hours as constraints in an integer optimisation problem.
  - Generated a four-week rota for 60 volunteers in under five seconds on a laptop.
  - Highlighted unfilled shifts and listed available substitutes so coordinators could resolve gaps manually.
]

= Skills
*Programming Languages:* Rust, Python, JavaScript, SQL \
*Technologies:* Git, Linux, Docker, Axum, React, SQLite, SciPy, Codex \
*Languages:* English (native), French (professional working proficiency)
