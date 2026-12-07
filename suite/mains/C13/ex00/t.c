#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
int main(void){
    t_btree *n = btree_create_node("x");
    printf("%s %d %d\n", (char *)n->item, n->left == 0, n->right == 0);
    free(n);
    return 0;
}
