// Click any figure image to see it full size; click or Esc to close.
document.addEventListener('click', function (e) {
  var img = e.target.closest('figure img');
  if (img) {
    var lb = document.createElement('div');
    lb.className = 'lb';
    lb.setAttribute('role', 'dialog');
    lb.setAttribute('aria-label', img.alt || 'Screenshot');
    var big = document.createElement('img');
    big.src = img.getAttribute('data-full') || img.src;
    big.alt = img.alt;
    lb.appendChild(big);
    document.body.appendChild(lb);
    lb.addEventListener('click', function () { lb.remove(); });
    return;
  }
});
document.addEventListener('keydown', function (e) {
  if (e.key === 'Escape') { var lb = document.querySelector('.lb'); if (lb) lb.remove(); }
});
