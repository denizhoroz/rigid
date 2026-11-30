 

# folder-layout

```
example-project/
|- AGENTS.md				# "read .project/README.md first"
|- .project/				# will consist of the project's context for ai-human interaction
|-- config.yaml				# workspace configuration
|-- README.md				# will act as a table of contents to redirect agents to other files, automatically created no manual change
|-- PROJECT.md				# project's most general overview file, empty and manually changed
|-- ROADMAP.md				# project's roadmap and milestones, fields are created automatically, manually edited
|-- STATUS.md				# shows general progress, phases especially, no specific logs, automatically updated no manual change
|-- spec/
|--- design/				# project's general and specific design decisions
|---- DESIGN.md				# design file for general
|---- areas/				# design files for specific areas if it exists
|--- architecture/			# project architecture details
|---- ARCHITECTURE.md		# project's general architecture
|---- CONVENTIONS.md		# project's coding conventions (test, build, lint, run)
|---- areas/
|-- issues/
|--- backlog/				# ideas and requests, not yet ready
|--- todo/					# planned, ready to start
|--- in-progress/			# issues in progress
|--- in-review/				# done, waiting for review
|--- completed/				# completed issues
|--- archived/				# archived issues
|-- docs/
|--- resource/				# researched information imported here
|--- drafts/				# files started writing goes here, changes over time
|--- permanent/				# complete written files goes here 
|-- forms/					# decision forms to be grilled by the user
|--- open/					# newly created ones or in progress ones
|--- applied/				# ones that are complete and exhausted and ingested
```
