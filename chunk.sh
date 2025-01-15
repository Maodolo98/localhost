curl -X POST \
     -H "Transfer-Encoding: chunked" \
     -H "Content-Type: textplain/txt"\
     --data-binary @text.php \
     http://127.0.0.1:9090/upload