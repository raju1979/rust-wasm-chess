import init, { ChessGame } from './pkg/rust_wasm_chess.js';

let board = null;
let game = null;
let $status = $('#status');
let $fen = $('#fen');
let $pgn = $('#pgn');
let $evaluation = $('#evaluation');
let $history = $('#history');

function onDragStart (source, piece, position, orientation) {
  // do not pick up pieces if the game is over
  if (game.is_game_over()) return false;

  // only pick up pieces for the side to move
  if ((game.turn() === 'white' && piece.search(/^b/) !== -1) ||
      (game.turn() === 'black' && piece.search(/^w/) !== -1)) {
    return false;
  }
}

function onDrop (source, target) {
  // see if the move is legal
  let move = game.make_move(source, target);

  // illegal move
  if (!move) return 'snapback';

  updateStatus();
  
  // Make random computer move
  window.setTimeout(makeComputerMove, 250);
}

function makeComputerMove() {
    $('#thinking').show();
    // Allow UI to update before blocking with calculation (though wasm is synchronous here)
    window.setTimeout(() => {
        let move = game.computer_move();
        if (move) {
            board.position(game.fen());
            updateStatus();
        }
        $('#thinking').hide();
    }, 50);
}

// update the board position after the piece snap
// for castling, en passant, pawn promotion
function onSnapEnd () {
  board.position(game.fen());
}

function updateStatus () {
  let status = '';

  let moveColor = 'White';
  if (game.turn() === 'black') {
    moveColor = 'Black';
  }

  // checkmate?
  if (game.is_game_over()) {
      status = 'Game over';
  } else {
      status = moveColor + ' to move';
      if (game.is_in_check()) {
          status += ' (Check!)';
      }
  }

  $status.html(status);

  // Update Evaluation
  let evalScore = game.get_evaluation();
  $evaluation.text(evalScore);
  if (evalScore > 0) {
      $evaluation.removeClass('bg-danger bg-primary').addClass('bg-success');
  } else if (evalScore < 0) {
      $evaluation.removeClass('bg-success bg-primary').addClass('bg-danger');
  } else {
      $evaluation.removeClass('bg-success bg-danger').addClass('bg-primary');
  }

  // Update History
  let historyStr = game.get_history();
  if (historyStr) {
      let moves = historyStr.split(',');
      let html = '';
      for (let i = 0; i < moves.length; i += 2) {
          let num = (i / 2) + 1;
          let w = moves[i];
          let b = moves[i+1] ? moves[i+1] : '';
          html += `<div class="list-group-item bg-dark text-light border-secondary">
                    <span class="text-secondary me-2">${num}.</span>
                    <span class="fw-bold text-white me-3">${w}</span>
                    <span class="fw-bold text-white">${b}</span>
                   </div>`;
      }
      $history.html(html);
      // Auto scroll to bottom
      let historyEl = document.getElementById('history');
      historyEl.scrollTop = historyEl.scrollHeight;
  } else {
      $history.html('');
  }
}

async function run() {
    // Initialize Wasm
    await init();
    
    game = new ChessGame();

    let config = {
        draggable: true,
        position: 'start',
        onDragStart: onDragStart,
        onDrop: onDrop,
        onSnapEnd: onSnapEnd,
        pieceTheme: 'https://chessboardjs.com/img/chesspieces/wikipedia/{piece}.png'
    };
    
    board = Chessboard('board', config);

    updateStatus();
    
    $('#resetBtn').on('click', function() {
        game.reset();
        board.start();
        updateStatus();
    });

    $('#difficulty').on('change', function() {
        let depth = parseInt(this.value);
        game.set_depth(depth);
    });
}

run();
