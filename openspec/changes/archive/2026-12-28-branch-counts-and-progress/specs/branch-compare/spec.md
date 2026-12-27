## ADDED Requirements

### Requirement: Progress while opening
While opening compare pages, `jef compare` SHALL show the progress line for tabs (see target-discovery "Progress line for other items"), labelled `tabs opened`. With `-n` nothing is opened and no such line is shown.

#### Scenario: Opening tabs
- **WHEN** `jef compare feature` opens 9 tabs on a terminal and 2 are open
- **THEN** stderr shows `2/9 tabs opened` with the repository being worked on
