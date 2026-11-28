<script lang=\"ts\">
  import { cn } from '/utils';

  interface CardProps {
    class?: string;
    children: Snippet;
  }

  let { class: className, children } = ();
</script>

<div class={cn('rounded-lg border bg-card text-card-foreground shadow-sm', className)}>
  {@render children()}
</div>
