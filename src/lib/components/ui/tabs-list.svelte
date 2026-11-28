<script lang=\"ts\">
  import { cn } from '/utils';

  interface TabsListProps {
    class?: string;
    children: Snippet;
  }

  let { class: className, children } = ();
</script>

<div
  class={cn(
    'inline-flex h-10 items-center justify-center rounded-md bg-muted p-1 text-muted-foreground',
    className
  )}
  role=\"tablist\"
  aria-orientation=\"horizontal\"
>
  {@render children()}
</div>
