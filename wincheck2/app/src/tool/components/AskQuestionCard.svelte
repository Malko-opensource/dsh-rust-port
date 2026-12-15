<!-- Port of AskQuestionCard (packages/client/ui-tool/src/client/tool/components/AskQuestionCard.tsx): ask-user
     transcript rendering from validated plain card data — the answered or unanswered question list. -->
<script>
  import css from '../../ported/packages/client/ui-tool/src/client/tool/components/AskQuestionCard.module.css';
  let {card} = $props();
</script>
{#if card.kind === 'unanswered'}<div class={css.card}><p class={css.verdict}>{card.verdict}</p><ul class={css.questionList}>{#each card.questions as question (question.id)}<li
  class={css.unansweredQuestion}>{question.question}</li>{/each}</ul></div>{:else}<dl class={css.card}>{#each card.questions as question (question.id)}<div
  class={css.item}><dt class={css.question}>{question.question}</dt><dd class={css.answer}>{#if question.answers.length === 0}<span
  class={css.skipped}>{card.skippedLabel}</span>{:else}{#each question.answers as answer}<span class={css.answerLine}>{answer}</span>{/each}{/if}</dd></div>{/each}</dl>{/if}
