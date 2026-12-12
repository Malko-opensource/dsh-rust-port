<!-- Port of Fill in client-ui-forge/src/client/review-page/ReviewSkeleton.tsx. -->
<script>
  import clsx from 'clsx';
  import loading from '../../../ported/packages/experimental/client-ui-forge/src/client/ChangesLoading.module.css';
  let { className, width } = $props();
</script>
<span class={clsx(loading.fill, className)} style:width={width}></span>
