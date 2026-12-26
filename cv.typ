#set page(paper: "a4", margin: 12mm)
#set text(font: "LiterationSans Nerd Font", size: 11pt, lang: "en")
#set par(leading: 5.1pt, spacing: 5pt)
#set list(indent: 0pt, body-indent: 14pt)
#show link: underline
#show heading.where(level: 1): it => block(above: 14pt, below: 7pt, inset: (bottom: 2pt), stroke: (bottom: 0.6pt), width: 100%)[
  #text(size: 12pt, weight: "bold", upper(it.body))
]

#let web(url) = link(url, url.replace(regex("^https?://(www[.])?"), ""))

#let header(person) = {
  text(size: 23pt, weight: "bold", person.name)
  let contacts = (
    if "email" in person { link("mailto:" + person.email, person.email) },
    if "linkedin" in person { web(person.linkedin) },
    if "github" in person { web(person.github) },
  ).filter(item => item != none)
  if contacts.len() > 0 {
    linebreak()
    contacts.join([ | ])
  }
}

#let render(cv) = {
  header(cv.header)
}

#render(json("cv.json"))
