<script lang=\"ts\">
  import { cn } from '/utils';

  interface SelectProps {
    value: string;
    onValueChange: (value: string) => void;
    class?: string;
    children: Snippet;
    placeholder?: string;
  }

  let { value, onValueChange, class: className, children, placeholder = 'Select...' } = ();
</script>

<div class={cn('relative', className)}>
  {@render children()}
</div>
