import { parseGoalCommand, renderGoal } from './lifted-command-goal.ts'
import { renderGoalRoundPrompt } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/goal/goal-round-driver/src/prompt.ts'
const goal = {id:'g', revision:2, objective:'Fix "it"', phase:'blocked', blockedReason:{code:'needs-input', message:'Need key'}, maxGoalRounds:8, roundsStarted:3, createdAt:1, updatedAt:2, activation:'disarmed'}
console.log(JSON.stringify({
  parse: ['', '  CLEAR ', 'pause', 'Resume', 'edit', 'edit  new obj ', 'EDIT\tx', 'editor thing', 'build it'].map(parseGoalCommand),
  render: renderGoal('Goal', goal).text,
  renderActive: renderGoal('Goal created', {...goal, phase:'active', blockedReason: undefined, activation:'armed'}).text,
  prompt: renderGoalRoundPrompt(goal, 4)[0].text,
}))
