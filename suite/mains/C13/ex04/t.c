#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
void btree_insert_data(t_btree **root, void *item, int (*cmpf)(void *, void *));
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
static void free_tree(t_btree *n){ if(!n)return; free_tree(n->left); free_tree(n->right); free(n); }
int main(void){
    t_btree *r = 0;
    btree_insert_data(&r, "b", cmp);
    btree_insert_data(&r, "a", cmp);
    btree_insert_data(&r, "c", cmp);
    btree_insert_data(&r, "b", cmp);
    printf("%s %s %s %s\n", (char *)r->item, (char *)r->left->item, (char *)r->right->item, (char *)r->right->left->item);
    free_tree(r);
    return 0;
}
