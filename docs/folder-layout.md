 

# folder-layout

```
example-project/
|- AGENTS.md				# "read .project/README.md first"
|- .project/				# will consist of the project's context for ai-human interaction
|-- config.yaml				# workspace configuration
|-- README.md				# will act as a table of contents to redirect agents to other files, automatically created no manual change
|-- PROJECT.md				# project's most general overview file, empty and manually changed
|-- ROADMAP.md				# project's roadmap and milestones, fields are created automatically, manually edited
|-- SKILL.md				# teaches the agent how to use the tool
|-- spec/
|--- design/				# project's general and specific design decisions
|---- DESIGN.md				# design file for general
|---- MODEL.md				# design model, not defined yet
|---- areas/				# design files for specific areas if it exists
|--- architecture/			# project architecture details
|---- ARCHITECTURE.md		# project's general architecture
|---- CONVENTIONS.md		# project's coding conventions (test, build, lint, run)
|---- MODEL.md				# architecture model, not defined yet
|---- areas/
|--- behavior/				# what the project does: features, rules, edge cases
|---- BEHAVIOR.md			# project's general behavior
|---- MODEL.md				# behavior model, not defined yet
|---- areas/				# behavior for specific areas if it differs
|-- issues/
|--- backlog/				# ideas and requests, not yet ready
|--- todo/					# planned, ready to start
|--- in-progress/			# issues in progress
|--- in-review/				# done, waiting for review
|--- completed/				# completed issues
|--- archived/				# archived issues
|-- docs/
|--- resources/				# researched information imported here
|--- drafts/				# files started writing goes here, changes over time
|--- permanent/				# complete written files goes here 
|--- assets/				# images, diagrams and files used by docs
|-- forms/					# decision forms to be grilled by the user, deleted once applied
```
