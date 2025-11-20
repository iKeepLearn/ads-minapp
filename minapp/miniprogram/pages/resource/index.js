import {
    requestWithRetry,
    downloadFile,
    baseUrl,
    copyToClipboard
} from '../../utils/util.js'
Page({
    data: {
        currentData: [],
        page: 0,
    },

    onLoad: function (e) {
        this.getDetail(e.id)
    },



    async getDetail(id) {
        const detail = await requestWithRetry('resource/item', {
            id
        })
        this.setData({
            detail
        })
    },

    async viewDoc() {
        const {
            id,
            fileId
        } = this.data.detail
        wx.showLoading({
            title: '请稍候...',
            mask: true
        })
        try {
            const url = `${baseUrl}/file/item/${fileId}`
            requestWithRetry('resource/history', {
                id
            }, 'POST')
            const filePath = await downloadFile(url)
            copyToClipboard(url)
            wx.openDocument({
                filePath,
                showMenu: true
            })

        } catch (err) {
            console.log('view doc err', err)
        } finally {
            wx.hideLoading()
        }
    },

})