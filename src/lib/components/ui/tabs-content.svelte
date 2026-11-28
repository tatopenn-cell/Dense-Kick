<script lang=\"ts\">
  import { cn } from '/utils';

  interface TabsContentProps {
    value: string;
    class?: string;
    children: Snippet;
  }

  let { value, class: className, children } = ();
</script>

<div
  class={cn('mt-2 ring-offset-background focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2', className)}
  role=\"tabpanel\"
  aria-labelledby=\"\"
>
  {@render children()}
</div>
