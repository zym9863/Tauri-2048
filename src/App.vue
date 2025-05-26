<script setup lang="ts">
import { ref, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";

interface GameState {
  board: number[][];
  score: number;
  game_over: boolean;
  won: boolean;
}

const gameState = ref<GameState>({
  board: [],
  score: 0,
  game_over: false,
  won: false,
});

const showGameOver = ref(false);
const showWin = ref(false);
const isAnimating = ref(false);

// 初始化新游戏
async function newGame() {
  try {
    gameState.value = await invoke("new_game");
    showGameOver.value = false;
    showWin.value = false;
  } catch (error) {
    console.error("创建新游戏失败:", error);
  }
}

// 执行移动
async function makeMove(direction: string) {
  if (isAnimating.value || gameState.value.game_over) return;
  
  try {
    isAnimating.value = true;
    const newState: GameState = await invoke("make_move", {
      gameState: gameState.value,
      direction,
    });
    
    // 添加动画延迟
    setTimeout(() => {
      gameState.value = newState;
      
      if (newState.won && !showWin.value) {
        showWin.value = true;
      }
      
      if (newState.game_over) {
        showGameOver.value = true;
      }
      
      isAnimating.value = false;
    }, 150);
    
  } catch (error) {
    console.error("移动失败:", error);
    isAnimating.value = false;
  }
}

// 获取AI提示
async function getHint() {
  try {
    const bestMove = await invoke("get_best_move", {
      gameState: gameState.value,
    });
    alert(`建议移动方向: ${getDirectionText(bestMove as string)}`);
  } catch (error) {
    console.error("获取提示失败:", error);
  }
}

function getDirectionText(direction: string): string {
  const directions = {
    up: "上",
    down: "下",
    left: "左",
    right: "右",
  };
  return directions[direction as keyof typeof directions] || direction;
}

// 获取数字方块的CSS类
function getTileClass(value: number): string {
  if (value === 0) return "tile-empty";
  return `tile-${value}`;
}

// 键盘事件处理
function handleKeyPress(event: KeyboardEvent) {
  const keyMap: { [key: string]: string } = {
    ArrowUp: "up",
    ArrowDown: "down",
    ArrowLeft: "left",
    ArrowRight: "right",
    w: "up",
    s: "down",
    a: "left",
    d: "right",
    W: "up",
    S: "down",
    A: "left",
    D: "right",
  };

  const direction = keyMap[event.key];
  if (direction) {
    event.preventDefault();
    makeMove(direction);
  }
}

// 继续游戏
function continueGame() {
  showWin.value = false;
}

// 组件挂载时初始化
onMounted(() => {
  newGame();
  window.addEventListener("keydown", handleKeyPress);
});

onUnmounted(() => {
  window.removeEventListener("keydown", handleKeyPress);
});
</script>

<template>
  <div class="game-container">
    <div class="heading">
      <h1 class="title">2048</h1>
      <div class="scores-container">
        <div class="score-container">
          <div class="score-label">分数</div>
          <div class="score">{{ gameState.score }}</div>
        </div>
      </div>
    </div>

    <div class="above-game">
      <p class="game-intro">
        <strong class="important">玩法：</strong> 使用方向键移动数字方块。当两个相同数字的方块碰撞时，它们会合并为一个！
      </p>
      <div class="game-controls">
        <button @click="newGame" class="restart-button">新游戏</button>
        <button @click="getHint" class="hint-button" :disabled="gameState.game_over">提示</button>
      </div>
    </div>

    <div class="game-container-inner">
      <div class="grid-container">
        <div class="grid-row" v-for="(row, i) in gameState.board" :key="i">
          <div
            class="grid-cell"
            v-for="(cell, j) in row"
            :key="j"
            :class="getTileClass(cell)"
          >
            <span v-if="cell > 0" class="tile-inner">{{ cell }}</span>
          </div>
        </div>
      </div>

      <div class="tile-container">
        <!-- 动画瓦片将在这里渲染 -->
      </div>
    </div>

    <!-- 游戏结束弹窗 -->
    <div v-if="showGameOver" class="game-message game-over">
      <p>
        <strong>游戏结束！</strong>
      </p>
      <div class="lower">
        <button @click="newGame" class="retry-button">重试</button>
      </div>
    </div>

    <!-- 胜利弹窗 -->
    <div v-if="showWin" class="game-message game-won">
      <p>
        <strong>你赢了！</strong>
      </p>
      <div class="lower">
        <button @click="newGame" class="retry-button">重新开始</button>
        <button @click="continueGame" class="keep-playing-button">继续游戏</button>
      </div>
    </div>

    <p class="game-explanation">
      <strong class="important">如何游戏：</strong> 使用你的
      <strong>方向键</strong> 移动瓦片。当两个相同数字的瓦片接触时，它们
      <strong>合并为一个！</strong>
    </p>
  </div>
</template>

<style scoped>
/* 基础样式 */
.game-container {
  width: 500px;
  margin: 0 auto;
  color: #776e65;
  font-family: "Clear Sans", "Helvetica Neue", Arial, sans-serif;
  font-size: 16px;
  line-height: 1.65;
}

.heading {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 10px;
}

.title {
  color: #776e65;
  font-size: 48px;
  font-weight: bold;
  margin: 0;
  display: block;
  float: left;
}

.scores-container {
  float: right;
  text-align: right;
}

.score-container {
  position: relative;
  display: inline-block;
  background: #bbada0;
  padding: 3px 25px;
  font-size: 18px;
  height: auto; /* Changed */
  line-height: normal; /* Changed */
  font-weight: bold;
  border-radius: 3px;
  color: white;
  margin-left: 5px;
  text-align: center;
}

.score-label {
  font-size: 13px;
  line-height: 13px;
  text-transform: uppercase;
  color: #eee4da; /* Reverted color */
}

.score {
  font-size: 25px;
  line-height: 1; /* Added */
}

.above-game {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 20px;
}

.game-intro {
  float: left;
  line-height: 42px;
  margin: 0;
  flex: 1;
  font-size: 14px;
}

.game-controls {
  display: flex;
  gap: 10px;
}

.restart-button, .hint-button {
  background: #8f7a66;
  border-radius: 3px;
  padding: 0 20px;
  color: #f9f6f2;
  height: 40px;
  line-height: 42px;
  border: none;
  cursor: pointer;
  font-size: 14px;
  transition: all 0.3s ease;
}

.restart-button:hover, .hint-button:hover {
  background: #9f8a76;
}

.hint-button:disabled {
  background: #ccc;
  cursor: not-allowed;
}

/* 游戏网格 */
.game-container-inner {
  position: relative;
  padding: 15px;
  cursor: default;
  user-select: none;
  touch-action: none;
  background: #bbada0;
  border-radius: 10px;
  width: 500px;
  height: 500px;
  box-sizing: border-box;
}

.grid-container {
  position: absolute;
  z-index: 1;
}

.grid-row {
  margin-bottom: 15px;
  display: flex;
}

.grid-row:last-child {
  margin-bottom: 0;
}

.grid-cell {
  width: 106.25px;
  height: 106.25px;
  background: rgba(238, 228, 218, 0.35);
  border-radius: 6px;
  margin-right: 15px;
  position: relative;
  display: flex;
  justify-content: center;
  align-items: center;
  font-weight: bold;
  z-index: 10;
  font-size: 35px;
  transition: all 0.15s ease-in-out;
}

.grid-cell:last-child {
  margin-right: 0;
}

.tile-inner {
  line-height: 1;
  text-align: center;
  font-weight: bold;
}

/* 瓦片颜色 */
.tile-empty {
  background: rgba(238, 228, 218, 0.35);
}

.tile-2 {
  background: #eee4da;
  color: #776e65;
}

.tile-4 {
  background: #ede0c8;
  color: #776e65;
}

.tile-8 {
  background: #f2b179;
  color: #f9f6f2;
}

.tile-16 {
  background: #f59563;
  color: #f9f6f2;
}

.tile-32 {
  background: #f67c5f;
  color: #f9f6f2;
}

.tile-64 {
  background: #f65e3b;
  color: #f9f6f2;
}

.tile-128 {
  background: #edcf72;
  color: #f9f6f2;
  font-size: 30px;
}

.tile-256 {
  background: #edcc61;
  color: #f9f6f2;
  font-size: 30px;
}

.tile-512 {
  background: #edc850;
  color: #f9f6f2;
  font-size: 30px;
}

.tile-1024 {
  background: #edc53f;
  color: #f9f6f2;
  font-size: 25px;
}

.tile-2048 {
  background: #edc22e;
  color: #f9f6f2;
  font-size: 25px;
}

.tile-4096 {
  background: #3c3a32;
  color: #f9f6f2;
  font-size: 20px;
}

/* 游戏消息 */
.game-message {
  display: block;
  position: absolute;
  top: 0;
  right: 0;
  bottom: 0;
  left: 0;
  background: rgba(238, 228, 218, 0.73);
  z-index: 100;
  text-align: center;
  border-radius: 10px;
}

.game-message p {
  font-size: 60px;
  font-weight: bold;
  height: 60px;
  line-height: 60px;
  margin-top: 222px;
}

.game-message .lower {
  display: block;
  margin-top: 59px;
}

.game-message.game-won {
  background: rgba(237, 194, 46, 0.5);
  color: #f9f6f2;
}

.game-message.game-won p {
  color: #f9f6f2;
}

.game-message.game-over {
  background: rgba(238, 228, 218, 0.73);
}

.game-message.game-over p {
  color: #776e65;
}

.retry-button, .keep-playing-button {
  display: inline-block;
  background: #8f7a66;
  border-radius: 3px;
  padding: 0 20px;
  color: #f9f6f2;
  height: 40px;
  line-height: 42px;
  text-decoration: none;
  border: none;
  cursor: pointer;
  margin-left: 9px;
  transition: all 0.3s ease;
}

.retry-button:hover, .keep-playing-button:hover {
  background: #9f8a76;
}

.game-explanation {
  margin-top: 30px;
  font-size: 14px;
  line-height: 1.65;
  color: #776e65;
}

.important {
  color: #776e65;
}

/* 动画容器 */
.tile-container {
  position: absolute;
  z-index: 2;
}

/* 响应式设计 */
@media screen and (max-width: 520px) {
  .game-container {
    width: 280px;
    margin: 0 auto;
  }

  .game-container-inner {
    width: 280px;
    height: 280px;
    padding: 10px;
  }

  .grid-cell {
    width: 57.5px;
    height: 57.5px;
    margin-right: 10px;
    font-size: 25px;
  }

  .grid-row {
    margin-bottom: 10px;
  }

  .tile-128, .tile-256, .tile-512 {
    font-size: 20px;
  }

  .tile-1024, .tile-2048 {
    font-size: 15px;
  }

  .tile-4096 {
    font-size: 12px;
  }

  .title {
    font-size: 32px;
  }

  .above-game {
    flex-direction: column;
    align-items: flex-start;
    gap: 10px;
  }

  .game-controls {
    align-self: stretch;
  }

  .restart-button, .hint-button {
    flex: 1;
  }
}
</style>
