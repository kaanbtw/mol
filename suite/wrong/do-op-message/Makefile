NAME = do-op
SRC = main.c
CC = cc
CFLAGS = -Wall -Wextra -Werror -std=gnu17

all: $(NAME)

$(NAME): $(SRC)
	$(CC) $(CFLAGS) $(SRC) -o $(NAME)

clean:
	rm -f *.o

fclean: clean
	rm -f $(NAME)

re: fclean all

.PHONY: all clean fclean re
