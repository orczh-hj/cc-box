<template>
  <!-- 打赏引导咖啡图标（彩色小插画，深/浅主题双配色）。
       sway=true 时摇晃一次（配合热气轻飘），由外部控制时机：
       首页按 7 天静默期进入时摇一次；关于页每次进入摇一次 -->
  <svg class="coffee-icon" :class="{ sway }" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <!-- Saucer -->
    <ellipse class="saucer" cx="11.5" cy="20.5" rx="10" ry="2.5"/>
    <g class="coffee-body">
      <!-- Handle -->
      <path class="cup" fill-rule="evenodd"
            d="M18 9h2a3.5 3.5 0 0 1 0 7h-3v-2h3 a1.5 1.5 0 0 0 0-3h-2V9Z"/>
      <!-- Cup body -->
      <path class="cup"
            d="M3 9.5h16l-1.2 6.8 C17.3 19.2 14.8 21 11 21 s-6.3-1.8-6.8-4.7L3 9.5Z"/>
      <!-- Cup rim -->
      <ellipse class="cup" cx="11" cy="9.5" rx="8" ry="3.8"/>
      <!-- Coffee surface -->
      <ellipse class="liquid" cx="11" cy="9.5" rx="6.5" ry="2.8"/>
      <!-- Heart-shaped latte art -->
      <path class="foam"
            d="M11 11.6 C9.8 10.9 7.5 10.1 7.5 9.1 C7.5 7.8 10 7.8 11 9 C12 7.8 14.5 7.8 14.5 9.1 C14.5 10.1 12.2 10.9 11 11.6Z"/>
      <!-- Soft ceramic highlight -->
      <path class="foam" opacity="0.35"
            d="M5.3 13.2Q6.2 13.6 7.3 13.8 L8 17.5Q6.2 17 5.9 15.6Z"/>
    </g>
    <!-- Steam -->
    <g class="steam" opacity="0.85">
      <path d="M8 5.2C4.8 3.2 9.5 2.4 7.8 0.5 C12 2.8 7 3.6 8 5.2Z"/>
      <path d="M13.5 4.8C10.5 2.9 15 2 13.3 0 C17.5 2.3 12.5 3.2 13.5 4.8Z"/>
    </g>
  </svg>
</template>

<script setup lang="ts">
defineProps<{
  /** 挂上即播放一次摇晃动画（1.2s），由外部控制时机与移除 */
  sway?: boolean
}>()
</script>

<style scoped>
.coffee-icon {
  width: 20px;
  height: 20px;
  overflow: visible;
  display: block;
}

.cup { fill: #c98245; }
.liquid { fill: #653820; }
.foam { fill: #fff0d4; }
.saucer { fill: #e8b96b; }
.steam { fill: #c5a080; }

:root[data-theme='dark'] .cup { fill: #e5a460; }
:root[data-theme='dark'] .liquid { fill: #78452b; }
:root[data-theme='dark'] .foam { fill: #fff4df; }
:root[data-theme='dark'] .saucer { fill: #b88a48; }
:root[data-theme='dark'] .steam { fill: #dec3a5; }

.coffee-icon.sway .coffee-body {
  transform-origin: 50% 85%;
  animation: coffee-shake 1.2s ease-in-out;
}

.coffee-icon.sway .steam {
  animation: coffee-steam-drift 1.2s ease-in-out;
}

@keyframes coffee-shake {
  0%, 100% { transform: rotate(0deg); }
  20% { transform: rotate(-6deg); }
  40% { transform: rotate(6deg); }
  60% { transform: rotate(-3deg); }
  80% { transform: rotate(3deg); }
}

@keyframes coffee-steam-drift {
  0% { transform: translateY(0); opacity: 0.85; }
  50% { transform: translateY(-1.5px); opacity: 1; }
  100% { transform: translateY(-3px); opacity: 0.4; }
}

@media (prefers-reduced-motion: reduce) {
  .coffee-icon.sway .coffee-body,
  .coffee-icon.sway .steam {
    animation: none;
  }
}
</style>
