/*
- scratch buffer

*/

/*
- distinguish drawing from presentation
display.draw_rect(...);
display.draw_sprite(...);
display.clear(...);

// Eventually:
display.flush().await?;
*/

/*
====== Logic =======
1. Display manager owns frame buffer (generic size)
2. Application layer will write frame data to the display manager
3. One writing frame data display manager will update its frame buffer AND also identity dirty regions
and build the list of rectangles to be sent to display device
4. Flush ops will read the buffer data to scratch buffer and send command to display driver
*/
