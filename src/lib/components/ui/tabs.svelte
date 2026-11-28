<script lang=\"ts\">
  import { cn } from '/utils';

  interface TabsProps {
    value: string;
    onValueChange: (value: string) => void;
    class?: string;
    children: Snippet;
    defaultValue?: string;
    orientation?: 'horizontal' | 'vertical';
  }

  let { value, onValueChange, class: className, children, defaultValue, orientation = 'horizontal' } = ();
</script>

<div class={cn('flex', orientation === 'horizontal' ? 'flex-col' : 'flex-row', className)}>
  {@render children()}
</div>
