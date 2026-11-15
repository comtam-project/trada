<script lang="ts">
  import "#lib/comtam-css/main.scss";

  let { children } = $props();
</script>
{@render children()}

<style>
:global(body) {
  background-color: var(--ct-grey-50);
  font-family: var(--ct-body-font);
  font-weight: 400;
  font-style: normal;
  color: var(--ct-body-color);
}
</style>
